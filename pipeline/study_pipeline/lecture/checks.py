"""P3: deterministic checks on a claims ledger against its evidence pack. No model calls.

Check IDs follow the design report (docs/LECTURE_PIPELINE.md §검사):
  D1 citation shape   transcript hash, every lecture claim cites ≥1 existing cue range, ≤3 ranges, ≤90 s each   drop
  D2 in-segment       cited cues fall inside the claim's segment (±30 s)                                     drop
  D3 time order       ranges run forward and don't overlap; claims of one field don't jump backwards           drop / alert
  D4 terms            Latin-script terms of the claim occur in the cited cues ±60 s (aliases, plural, edit 1)  alert
  D5 numbers          digits / Korean counters of the claim occur in the cited cues ±60 s (English words too)  alert
  D6 slides           slide numbers need a real PDF deck and must be ≤ deckPageCount (check.slide_provenance)  drop
  D7 copy             12 consecutive transcript words (check.find_copy, same rule as `ingest check`)          drop
  D8 meta             meta claims (date, instructor …) must cite a meta source m* that contains the values     drop
  D9 atomic           one sentence, ≤200 chars, no ';'                                                        drop
  D11 no supplement   "보충(강의 밖)" sentences are forbidden (owner decision 3)                               drop
D4/D5 are alerts, not drops: ASR spelling and paraphrase make them noisy (report §1.3). They feed the judges.
"""

import json
import re
from dataclasses import dataclass, field
from decimal import Decimal
from fnmatch import fnmatch
from functools import lru_cache

import jsonschema
import yaml

from .. import config
from ..check import find_copy, shingles_of, slide_provenance
from .pack import cue_index

SEGMENT_TOLERANCE_SEC = 30
WINDOW_PAD_SEC = 60
MAX_RANGES = 3
MAX_RANGE_SEC = 90
MAX_CLAIM_CHARS = 200


@dataclass(frozen=True)
class Config:
    max_ranges: int | None = MAX_RANGES
    max_range_sec: float | None = MAX_RANGE_SEC
    segment_tolerance_sec: float = SEGMENT_TOLERANCE_SEC
    window_pad_sec: float = WINDOW_PAD_SEC


@dataclass
class Finding:
    check: str
    code: str
    level: str  # drop | alert
    token: str | None = None
    detail: str | None = None

    def as_dict(self) -> dict:
        d = {"check": self.check, "code": self.code, "level": self.level}
        if self.token is not None:
            d["token"] = self.token
        if self.detail:
            d["detail"] = self.detail[:300]
        return d


# ---------------------------------------------------------------- text features (claim side)

_LATIN = re.compile(r"[A-Za-z][A-Za-z0-9]*(?:[-+'][A-Za-z0-9]+)*")
# Function words and the slide label word (D6 owns slide labels).
_STOP_EN = {"the", "and", "for", "you", "are", "was", "were", "this", "that", "with", "but", "not", "have", "has",
            "can", "will", "all", "our", "your", "they", "them", "its", "from", "what", "which", "who", "how", "there"}
_STOP = {"the", "and", "for", "with", "from", "this", "that", "via", "per", "into", "are", "its", "slide", "slides", "etc"}
_SLIDE_REFS = [
    re.compile(r"[Ss]lides?\s*(\d+)(?:\s*[–\-~]\s*(\d+))?"),
    re.compile(r"슬라이드\s*(\d+)(?:\s*[–\-~]\s*(\d+))?"),
    re.compile(r"(\d+)\s*[–\-~]\s*(\d+)\s*장"),
    re.compile(r"(\d+)\s*(?:쪽|페이지)"),
    re.compile(r"\bp\.?\s?(\d+)(?:\s*[–\-~]\s*(\d+))?"),
]
_NUM = re.compile(r"(?<![A-Za-z0-9_.\-])(\d{1,3}(?:,\d{3})+|\d+(?:\.\d+)?)")
_DATE = re.compile(r"\b\d{4}-\d{2}-\d{2}\b")
# A Korean large-number unit right after the digits: 70억 is 7,000,000,000, not 70 (2026-12-15, L01 "7 billion").
_KO_SCALE = {"천": 10**3, "만": 10**4, "억": 10**8, "조": 10**12}
_KO_SCALED = re.compile(r"(?<![A-Za-z0-9_.\-])(\d{1,3}(?:,\d{3})+|\d+(?:\.\d+)?)\s?([천만억조])")
_EN_SCALED = re.compile(r"(?<![A-Za-z0-9_.\-])(\d+(?:\.\d+)?)\s+(thousand|million|billion|trillion)\b", re.I)
_KO_NATIVE = {"한": 1, "두": 2, "세": 3, "네": 4, "다섯": 5, "여섯": 6, "일곱": 7, "여덟": 8, "아홉": 9, "열": 10}
_KO_COUNTER = re.compile(
    r"(?<![가-힣])(" + "|".join(sorted(_KO_NATIVE, key=len, reverse=True)) + r")\s?(가지|갈래|개|단계|명|축|번|종|층|요소|계층|부분|범주|유형)"
)
_SUPPLEMENT = re.compile(r"보충\s*\(?\s*강의\s*밖|강의\s*밖|보충\s*:")
_META_KEY = re.compile(r"^[A-Za-z]+:\s*")
_SENT_END = re.compile(r"(?<=[.!?。])\s+(?=\S)")


def norm(s: str) -> str:
    return re.sub(r"[^a-z0-9]", "", s.lower())


def terms(text: str) -> list[str]:
    """Latin-script terms (≥3 normalized chars) in order of first appearance, deduplicated."""
    out, seen = [], set()
    for t in _LATIN.findall(_strip_slide_refs(text)):
        n = norm(t)
        if len(n) < 3 or n in _STOP or n.isdigit() or n in seen:
            continue
        seen.add(n)
        out.append(t)
    return out


def _strip_slide_refs(text: str) -> str:
    for rx in _SLIDE_REFS:
        text = rx.sub(" ", text)
    return text


def slide_numbers(text: str) -> list[int]:
    nums = []
    for rx in _SLIDE_REFS:
        for m in rx.finditer(text):
            nums += [int(g) for g in m.groups() if g]
    return nums


def _num_value(s: str) -> str:
    s = s.replace(",", "")
    return str(int(float(s))) if float(s).is_integer() else str(float(s))


def _scaled(digits: str, scale: int) -> str:
    return _num_value(str(Decimal(digits.replace(",", "")) * scale))


def numbers(text: str) -> list[str]:
    """Numbers the claim asserts, as normalized strings. Slide refs and digits glued to terms (GPT-4) excluded."""
    text = _strip_slide_refs(text)
    out = _DATE.findall(text)  # an ISO date is one token, not three numbers
    text = _DATE.sub(" ", text)
    for m in _KO_SCALED.finditer(text):  # the scaled value only: a bare 70 in the cues must not back 70억
        out.append(_scaled(m.group(1), _KO_SCALE[m.group(2)]))
    text = _KO_SCALED.sub(" ", text)
    out += [_num_value(m.group(1)) for m in _NUM.finditer(text)]
    out += [str(_KO_NATIVE[m.group(1)]) for m in _KO_COUNTER.finditer(text)]
    return list(dict.fromkeys(out))


def sentences(text: str) -> list[str]:
    return [s.strip() for s in _SENT_END.split(text.strip()) if s.strip()]


# ---------------------------------------------------------------- evidence side

_EN_UNITS = {w: i for i, w in enumerate(
    "zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen"
    " seventeen eighteen nineteen".split())}
_EN_TENS = {w: 10 * i for i, w in enumerate("_ _ twenty thirty forty fifty sixty seventy eighty ninety".split()) if w != "_"}
_EN_SCALE = {"hundred": 100, "thousand": 1000, "million": 10**6, "billion": 10**9, "trillion": 10**12}
_EN_ORD = {"first": 1, "second": 2, "third": 3, "fourth": 4, "fifth": 5, "sixth": 6, "seventh": 7, "eighth": 8, "ninth": 9, "tenth": 10}


def evidence_numbers(text: str) -> set[str]:
    """Digits plus spelled-out English numbers ('one thousand six hundred' -> 1600, 'fifth' -> 5).

    Words only combine the way numbers are spoken: tens + unit ('twenty one'), x hundred, x thousand,
    'and' after a scale word. 'two and three' stays 2 and 3, never 5.
    """
    vals = set(_DATE.findall(text)) | {_num_value(m.group(1)) for m in _NUM.finditer(_DATE.sub(" ", text))}
    vals |= {_scaled(m.group(1), _EN_SCALE[m.group(2).lower()]) for m in _EN_SCALED.finditer(text)}  # "7 billion" -> 7000000000 (the digits and the word stay too)
    total = cur = prev = None

    def flush():
        nonlocal total, cur
        if cur is not None or total is not None:
            vals.add(str((total or 0) + (cur or 0)))
        total = cur = None

    for w in re.findall(r"[a-z]+", text.lower()):
        if w in _EN_ORD:
            vals.add(str(_EN_ORD[w]))
        if w in _EN_UNITS or w in _EN_TENS:
            joins = prev in _EN_SCALE or prev == "and" or (prev in _EN_TENS and 0 < _EN_UNITS.get(w, 0) < 10)
            if cur is not None and not joins:
                flush()
            elif cur is None and total is not None and not joins:
                flush()
            cur = (cur or 0) + _EN_UNITS.get(w, 0) + _EN_TENS.get(w, 0)
        elif w in _EN_SCALE and (cur is not None or total is not None or prev == "a"):  # "a hundred"
            if w == "hundred":
                cur = (cur or 1) * 100
            else:
                total = (total or 0) + (cur or 1) * _EN_SCALE[w]
                cur = None
        elif w == "and" and prev in _EN_SCALE:
            pass
        else:
            flush()
        prev = w
    flush()
    return vals


@lru_cache(maxsize=1)
def _aliases_file() -> dict:
    p = config.OVERRIDES_DIR / "aliases.yaml"
    return yaml.safe_load(p.read_text()) or {} if p.exists() else {}


def aliases_for(lecture_id: str) -> dict[str, list[str]]:
    """{normalized claim term: [normalized transcript spellings]} from overrides/aliases.yaml ('*' + lecture)."""
    data = _aliases_file()
    out: dict[str, list[str]] = {}
    for key in ("*", lecture_id):
        for term, spellings in (data.get(key) or {}).items():
            out.setdefault(norm(term), []).extend(norm(s) for s in spellings)
    return out


def _edit1(a: str, b: str) -> bool:
    if a == b:
        return True
    if abs(len(a) - len(b)) > 1:
        return False
    if len(a) == len(b):
        return sum(x != y for x, y in zip(a, b)) == 1
    if len(a) > len(b):
        a, b = b, a
    return any(a == b[:i] + b[i + 1:] for i in range(len(b)))


class Window:
    """Normalized view of some cue text for term and number lookups."""

    def __init__(self, text: str):
        self.words = re.findall(r"[a-z0-9]+", text.lower())
        w = self.words
        self.vocab = set(w)
        self.joined = {w[i] + w[i + 1] for i in range(len(w) - 1)} | {w[i] + w[i + 1] + w[i + 2] for i in range(len(w) - 2)}
        # Initials of runs of content words only ('natural language processing' -> nlp), so that
        # short function words cannot spell a fabricated acronym by chance ('go read us' -> gru).
        content = [x if len(x) >= 3 and x not in _STOP_EN else "" for x in w]
        self.acronyms = {"".join(x[0] for x in content[i:i + k]) for k in range(2, 6)
                         for i in range(len(w) - k + 1) if all(content[i:i + k])}
        self.nums = evidence_numbers(text)

    def has_term(self, term: str, aliases: dict[str, list[str]]) -> bool:
        n = norm(term)
        for cand in [n, *aliases.get(n, [])]:
            forms = {cand, cand.rstrip("s"), cand + "s", cand + "es"}
            if forms & self.vocab or forms & self.joined:
                return True
            if term.isupper() and 2 <= len(cand) <= 5 and cand in self.acronyms:
                return True
            if len(cand) >= 6 and any(_edit1(cand, v) for v in self.vocab if abs(len(v) - len(cand)) <= 1):
                return True
        return False


# ---------------------------------------------------------------- ledger checks


@dataclass
class Evidence:
    pack: dict
    cues: list[dict] = field(init=False)
    segments: dict = field(init=False)
    shingles: frozenset = field(init=False)

    def __post_init__(self):
        self.cues = self.pack["cues"]
        self.segments = {s["id"]: s for s in self.pack["segments"]}
        self.shingles = shingles_of(" ".join(c["t"] for c in self.cues))
        self.meta = {m["id"]: m for m in self.pack.get("meta") or []}

    def cue(self, cid: str) -> dict | None:
        i = cue_index(cid)
        return self.cues[i - 1] if i and 1 <= i <= len(self.cues) else None

    def window(self, ranges: list[tuple[dict, dict]], pad: float) -> Window:
        spans = [(a["s"] - pad, b["e"] + pad) for a, b in ranges]
        return Window(" ".join(c["t"] for c in self.cues if any(c["e"] >= lo and c["s"] <= hi for lo, hi in spans)))


def deck_of(front: dict | None) -> int | None:
    """deckPageCount only when it belongs to a real PDF deck; a homepage 'deck' is no deck (2026-11-16 review)."""
    syl = (front or {}).get("syllabus") or {}
    url, pages = syl.get("slidesUrl") or "", syl.get("deckPageCount")
    if isinstance(pages, int) and re.search(r"\.pdf([?#].*)?$", url):
        return pages
    return None


def check_claim(claim: dict, ev: Evidence, cfg: Config, deck_pages: int | None, aliases: dict) -> list[Finding]:
    f: list[Finding] = []
    text = claim["textKo"]
    cue_cites = [c for c in claim["cites"] if "from" in c]
    meta_cites = [c["meta"] for c in claim["cites"] if "meta" in c]

    # D11 / D9: shape of the sentence itself.
    if _SUPPLEMENT.search(text):
        f.append(Finding("D11", "supplement-forbidden", "drop"))
    if len(text) > MAX_CLAIM_CHARS:
        f.append(Finding("D9", "too-long", "drop", detail=f"{len(text)} chars > {MAX_CLAIM_CHARS}"))
    if len(sentences(text)) > 1 or ";" in text:
        f.append(Finding("D9", "not-atomic", "drop", detail=f"{len(sentences(text))} sentences"))

    # D6: slide numbers.
    if nums := slide_numbers(text):
        if deck_pages is None:
            f.append(Finding("D6", "slide-without-deck", "drop", token=str(max(nums)), detail="no PDF deck with deckPageCount"))
        elif max(nums) > deck_pages:
            f.append(Finding("D6", "slide-beyond-deck", "drop", token=str(max(nums)), detail=f"> deckPageCount {deck_pages}"))

    # D7: copying (same 12-word rule as `ingest check`).
    if hit := find_copy(text, ev.shingles):
        f.append(Finding("D7", "copies-transcript", "drop", detail=f"{len(hit.split())} consecutive words"))

    # D8: meta claims stand on meta sources only.
    if claim["kind"] == "meta":
        srcs = [ev.meta[m] for m in meta_cites if m in ev.meta]
        if not srcs:
            f.append(Finding("D8", "meta-unsourced", "drop", detail="needs a cited meta source m* present in the pack"))
        else:
            w = Window(" ".join(m.get("text", "") for m in srcs))
            text = _META_KEY.sub("", text)  # "date: 2025-09-26" -> check the value, not the field name
            missing = [t for t in terms(text) if not w.has_term(t, aliases)] + [n for n in numbers(text) if n not in w.nums]
            if missing:
                f.append(Finding("D8", "meta-value-not-in-source", "drop", token=str(missing[0])))
        return f

    # D1: citation shape.
    if not cue_cites:
        f.append(Finding("D1", "no-citation", "drop"))
        return f
    if cfg.max_ranges is not None and len(cue_cites) > cfg.max_ranges:
        f.append(Finding("D1", "too-many-ranges", "drop", detail=f"{len(cue_cites)} > {cfg.max_ranges}"))
    ranges = []
    for c in cue_cites:
        a, b = ev.cue(c["from"]), ev.cue(c["to"])
        if a is None or b is None:
            f.append(Finding("D1", "unknown-cue", "drop", token=c["from"] if a is None else c["to"]))
            continue
        if cue_index(c["from"]) > cue_index(c["to"]):
            f.append(Finding("D3", "range-reversed", "drop", detail=f"{c['from']} > {c['to']}"))
            continue
        if cfg.max_range_sec is not None and b["e"] - a["s"] > cfg.max_range_sec:
            f.append(Finding("D1", "range-too-long", "drop", detail=f"{c['from']}–{c['to']} {b['e'] - a['s']:.0f}s > {cfg.max_range_sec}s"))
        ranges.append((a, b))
    if not ranges:
        return f

    # D3: several ranges run forward and do not overlap.
    for (a1, b1), (a2, b2) in zip(ranges, ranges[1:]):
        # By cue index only: neighbouring YouTube cues overlap in time, so a time test would misfire.
        if cue_index(a2["id"]) <= cue_index(b1["id"]):
            f.append(Finding("D3", "ranges-out-of-order", "drop", detail=f"{a2['id']} starts before {b1['id']} ends"))

    # D2: inside the claim's segment.
    seg = ev.segments.get(claim["segmentId"]) if claim["segmentId"] else None
    if claim["segmentId"] and seg is None:
        f.append(Finding("D2", "unknown-segment", "drop", token=claim["segmentId"]))
    elif seg:
        tol = cfg.segment_tolerance_sec
        for a, b in ranges:
            if a["s"] < seg["startSec"] - tol or b["e"] > seg["endSec"] + tol:
                f.append(Finding("D2", "outside-segment", "drop", detail=f"{a['id']}–{b['id']} not in {seg['id']} ±{tol:.0f}s"))

    # D4 / D5: claim terms and numbers against the cited cues ± pad.
    w = ev.window(ranges, cfg.window_pad_sec)
    for t in terms(text):
        if not w.has_term(t, aliases):
            f.append(Finding("D4", "term-not-in-cited-cues", "alert", token=t))
    for n in numbers(text):
        if n not in w.nums:
            f.append(Finding("D5", "number-not-in-cited-cues", "alert", token=n))
    return f


def _field_group(path: str) -> str:
    return re.sub(r"/\d+$", "", path)


def run(ledger: dict, pack: dict, cfg: Config = Config(), front: dict | None = None) -> dict:
    """Return a new ledger with `checks`, `status`, `dropReasons` filled. Input is not mutated."""
    out = json.loads(json.dumps(ledger))
    ev = Evidence(pack)
    deck = deck_of(front)
    aliases = aliases_for(ledger["lectureId"])
    stale = ledger["transcriptSha256"] != pack["transcriptSha256"]
    first_start: dict[str, list[tuple[int, float, str]]] = {}
    for c in out["claims"]:
        fs = check_claim(c, ev, cfg, deck, aliases)
        if stale:
            fs.insert(0, Finding("D1", "transcript-changed", "drop", detail="ledger transcriptSha256 != pack"))
        c["checks"] = [x.as_dict() for x in fs]
        cue = next((ev.cue(x["from"]) for x in c["cites"] if "from" in x and ev.cue(x["from"])), None)
        if cue is not None:
            first_start.setdefault(_field_group(c["field"]), []).append((c["order"], cue["s"], c["id"]))
    # D3 (alert): within one rendered field, sentences should not jump backwards in the lecture.
    by_id = {c["id"]: c for c in out["claims"]}
    for group in first_start.values():
        group.sort()
        for (_, s1, _), (_, s2, cid) in zip(group, group[1:]):
            if s2 + cfg.segment_tolerance_sec < s1:
                by_id[cid]["checks"].append(Finding("D3", "order-not-monotonic", "alert", detail=f"starts {s1 - s2:.0f}s before previous sentence").as_dict())
    for c in out["claims"]:
        drops = sorted({x["code"] for x in c["checks"] if x["level"] == "drop"})
        if drops:
            c["status"], c["dropReasons"] = "dropped", drops
        else:
            c.pop("dropReasons", None)
            # PR 1 has no judges: nothing passes beyond pending unless two judges already agreed.
            fams = {j["family"] for j in c.get("judges") or [] if j["verdict"] == "supported"}
            c["status"] = "kept" if c["status"] == "kept" and len(fams) >= 2 else "pending"
    return out


def coverage(ledger: dict, pack: dict, block_sec: int = 30) -> list[dict]:
    """D10 (report only): per segment, share of cues cited by non-dropped claims and the uncited 30 s blocks."""
    ev = Evidence(pack)
    cited: set[int] = set()
    for c in ledger["claims"]:
        if c["status"] == "dropped":
            continue
        for x in c["cites"]:
            if "from" in x and (i := cue_index(x["from"])) and (j := cue_index(x["to"])):
                cited.update(range(i, j + 1))
    rows = []
    for s in pack["segments"]:
        idx = [cue_index(c["id"]) for c in ev.cues if c["seg"] == s["id"]]
        blocks = []
        for t in range(int(s["startSec"]), int(s["endSec"]), block_sec):
            ids = [cue_index(c["id"]) for c in ev.cues if c["seg"] == s["id"] and t <= c["s"] < t + block_sec]
            if ids and not cited.intersection(ids):
                blocks.append(t)
        rows.append({"segmentId": s["id"], "cues": len(idx), "cited": len(cited.intersection(idx)),
                     "ratio": round(len(cited.intersection(idx)) / len(idx), 3) if idx else 0.0, "uncitedBlocksSec": blocks})
    return rows


# ---------------------------------------------------------------- lecture-file checks (frontmatter)


def short_path(front: dict, parts: list) -> str:
    """['segments', 2, 'slideUnits', 0, 'x'] -> 'segments/s03/units/u01/x' (ids, not indices)."""
    out, i, node = [], 0, front
    while i < len(parts):
        p = parts[i]
        if p == "segments" and i + 1 < len(parts) and isinstance(parts[i + 1], int):
            node = (front.get("segments") or [])[parts[i + 1]]
            out.append("segments/" + node["id"].rsplit("-", 1)[-1])
            i += 2
        elif p == "slideUnits" and i + 1 < len(parts) and isinstance(parts[i + 1], int):
            u = (node.get("slideUnits") or [])[parts[i + 1]]
            out.append("units/" + u["slideId"].rsplit("-", 1)[-1])
            i += 2
        else:
            out.append(str(p))
            i += 1
    return "/".join(out)


@lru_cache(maxsize=1)
def _lecture_validator():
    schema = json.loads(config.SCHEMA.read_text())
    return jsonschema.Draft202012Validator({**schema, "$ref": "#/$defs/lecture"})


def file_findings(front: dict) -> list[dict]:
    """Checks on a whole lecture file: content/schema.json, check.slide_provenance, D3 card timestamps.

    Each item: {path, check, code, level, detail}. Paths use short_path ids so they line up with claim fields.
    """
    out = []
    for e in _lecture_validator().iter_errors(front):
        path = short_path(front, list(e.absolute_path)) or "<root>"
        out.append({"path": path, "check": "schema", "code": "schema", "level": "drop", "detail": e.message[:200]})
    errors, warnings = slide_provenance(front)
    for level, msgs in (("drop", errors), ("alert", warnings)):
        for m in msgs:
            seg = re.search(r"segment (\S+-s(\d\d))", m)
            if seg:
                path = f"segments/s{seg.group(2)}/slideRange"
            elif "generation.sources" in m:
                path = "generation/sources"
            elif "timestampSec" in m:
                path = "segments/*/units/*/timestampSec"
            else:
                path = "<root>"
            out.append({"path": path, "check": "D6" if "slide" in m and "timestampSec" not in m else "D3",
                        "code": "slide-provenance", "level": level, "detail": m[:200]})
    for s in front.get("segments") or []:
        prev = None
        sid = s["id"].rsplit("-", 1)[-1]
        for u in s.get("slideUnits") or []:
            ts, uid = u.get("timestampSec"), u["slideId"].rsplit("-", 1)[-1]
            path = f"segments/{sid}/units/{uid}/timestampSec"
            if not isinstance(ts, int):
                continue
            if not s["startSec"] <= ts < s["endSec"]:
                out.append({"path": path, "check": "D3", "code": "timestamp-outside-segment", "level": "drop", "detail": f"{ts} not in {s['startSec']}..{s['endSec']}"})
            if prev is not None and ts < prev:
                out.append({"path": path, "check": "D3", "code": "timestamps-not-monotonic", "level": "drop", "detail": f"{ts} < {prev}"})
            prev = ts
    return out


def path_matches(path: str, where: str) -> bool:
    return fnmatch(path, where) or fnmatch(path, where + "/*") or fnmatch(where, path)
