"""Regression harness: how many of the 2026-11-16 review findings do the deterministic checks catch?

Input
  labels   pipeline/tests/fixtures/lecture_regression/<commit>.yaml (committed; locations and gist only,
           no transcript quotes)
  files    the failed lecture files at <commit>, copied out of git history into
           RAW_DIR/regression/<commit>/<repo path> by `ingest lecture-regress --fetch` (never committed)
  packs    built from RAW_DIR/yt/<lectureId>.json

The failed files carry no citations, so the harness runs them two ways:
  as-is         the real pipeline rule: an uncited lecture sentence is dropped (D1). Everything is
                dropped, which "catches" every finding and also every correct sentence. Reported once.
  segment-cite  every sentence cites its whole segment (D1 length/count limits off). This is the most
                generous citation a drafter could give, so what the checks still flag here is a lower
                bound on what they add once real per-sentence citations exist. This is the number to watch.

Scoring per finding (labels locate a finding to a field, not to one sentence)
  strict      a check fired at the finding's location AND it targets that kind of error: a structural
              check whose domain covers the finding's category (DOMAIN below), or a D4/D5 alert whose
              token is one the finding names (BPE, GRU, 95 …). The headline number.
  incidental  not strict, but some claim at the location was dropped for another reason (e.g. the
              field's first sentence names a slide number). The faulty sentence may or may not be the
              dropped one, so this is reported separately and never added to strict.
  loose       any check fired at the location. Upper bound only.
  Omission findings can only be caught by coverage (D10), which needs real citations, so all are 0 here.
"""

import json
import re
import subprocess
from collections import Counter
from pathlib import Path

import yaml

from .. import config
from ..check import split_front
from . import checks, judge, ledger, pack

LABELS_DIR = config.ROOT / "pipeline" / "tests" / "fixtures" / "lecture_regression"
# Which finding categories a structural check is evidence for.
DOMAIN = {
    "schema": {"slide-meta", "date", "link"},
    "D6": {"fabricated-slides", "slide-meta"},
    "D8": {"slide-meta", "date", "link"},
    "D3": {"timing"},
    "D11": {"unsupported"},
    # Judges (J1) answer "is this sentence stated by the excerpt"; that is evidence for content errors only.
    "J1": {"unsupported", "contradiction", "technical"},
}
TOKEN_CHECKS = {"D4", "D5"}
SEVERITIES = ("HIGH", "MED", "LOW")

_SEG_TEXT = ["summaryKo", "slideKeyPointsPlaceholder"]
_UNIT_TEXT = ["slideVisualBullets", "explanationArticleMd", "keyTakeawayKo", "notebookLmPrompt"]
_META = ["lectureNo", "date", "instructor", "syllabusUrl", "slidesTitle", "slidesUrl", "deckPageCount", "notebookLmUrl"]


def load_labels(commit: str) -> dict:
    if not _COMMIT.fullmatch(commit):
        raise ValueError(f"refusing commit {commit!r}")
    data = yaml.safe_load((LABELS_DIR / f"{commit}.yaml").read_text())
    ids = [f["id"] for f in data["findings"]]
    if len(ids) != len(set(ids)):
        raise ValueError("duplicate finding id in labels")
    for f in data["findings"]:
        if f["severity"] not in SEVERITIES or not f.get("where"):
            raise ValueError(f"label {f['id']}: needs severity in {SEVERITIES} and at least one location")
    return data


_COMMIT = re.compile(r"[0-9a-f]{7,40}")
_LECTURE_PATH = re.compile(r"content/lectures/[a-z0-9]+/[a-z0-9]+(?:-[a-z0-9]+)*-l[0-9]{2}\.md")


def failure_path(commit: str, repo_path: str, root: Path | None = None) -> Path:
    # Both parts come from a CLI flag and a labels file; neither may reach outside RAW_DIR/regression.
    if not _COMMIT.fullmatch(commit) or not _LECTURE_PATH.fullmatch(repo_path):
        raise ValueError(f"refusing commit {commit!r} / path {repo_path!r}")
    return (root or config.RAW_DIR) / "regression" / commit / repo_path


def fetch(commit: str, labels: dict, root: Path | None = None) -> list[Path]:
    """Copy the failed files out of git history (read-only `git show`) to RAW_DIR. Never writes into the repo."""
    out = []
    for lec in labels["lectures"].values():
        dest = failure_path(commit, lec["path"], root)
        blob = subprocess.run(["git", "-C", str(config.ROOT), "show", "--end-of-options", f"{commit}:{lec['path']}"],
                              check=True, capture_output=True).stdout
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(blob)
        out.append(dest)
    return out


def decompose(front: dict, body: str, by: str | None = None, at: str = "2026-11-16") -> dict:
    """Split a lecture file into one claim per sentence/bullet, in reading order. Citations left empty."""
    lid = front["id"]
    claims: list[dict] = []

    def add(seg_id, prefix, fld, text, kind="lecture"):
        text = str(text).strip()
        if not text:
            return
        n = sum(1 for c in claims if c["id"].startswith(f"{prefix}-k")) + 1
        claims.append({"id": f"{prefix}-k{n:03d}", "segmentId": seg_id, "field": fld, "order": len(claims),
                       "textKo": text, "kind": kind, "cites": [], "status": "pending"})

    syl = front.get("syllabus") or {}
    for k in _META:
        if k in syl:
            add(None, f"{lid}-meta", f"syllabus/{k}", f"{k}: {syl[k]}", "meta")
    for i, r in enumerate(syl.get("readingLinks") or []):
        add(None, f"{lid}-meta", f"syllabus/readingLinks/{i}", f"{r.get('title', '')} <{r.get('url', '')}>", "meta")

    for s in front.get("segments") or []:
        sid, short = s["id"], "segments/" + s["id"].rsplit("-", 1)[-1]
        add(sid, sid, f"{short}/title", s.get("title", ""))
        if s.get("slideRange"):
            add(sid, sid, f"{short}/slideRange", s["slideRange"])
        for key in _SEG_TEXT:
            for i, t in enumerate(_items(s.get(key))):
                add(sid, sid, f"{short}/{key}/{i}", t)
        for u in s.get("slideUnits") or []:
            up = f"{short}/units/{u['slideId'].rsplit('-', 1)[-1]}"
            add(sid, sid, f"{up}/slideNumberLabel", u.get("slideNumberLabel", ""))
            add(sid, sid, f"{up}/slideTitle", u.get("slideTitle", ""))
            for key in _UNIT_TEXT:
                for i, t in enumerate(_items(u.get(key))):
                    add(sid, sid, f"{up}/{key}/{i}", t)
    lines = [ln for ln in body.splitlines() if ln.strip() and not ln.lstrip().startswith("#")]
    for i, t in enumerate(checks.sentences(" ".join(lines))):
        add(None, f"{lid}-body", f"body/{i}", t)
    # Keep who really drafted the file: the judges must come from other families.
    drafter = by or (front.get("generation") or {}).get("by")
    if drafter not in judge.DRAFTER_FAMILY and drafter != "human":
        drafter = "regression"
    return {"version": ledger.VERSION, "lectureId": lid, "transcriptSha256": "0" * 64,
            "draft": {"by": drafter, "via": "regression", "at": at}, "claims": claims}


def _items(v) -> list[str]:
    """A list field stays one claim per item; a prose field is split into sentences."""
    if v is None:
        return []
    if isinstance(v, list):
        return [str(x) for x in v]
    return checks.sentences(str(v))


def cite_segments(led: dict, pk: dict) -> dict:
    """segment-cite mode: each lecture claim cites its whole segment; body sentences cite the whole lecture."""
    out = json.loads(json.dumps(led))
    segs = {s["id"]: s for s in pk["segments"]}
    whole = {"from": pk["cues"][0]["id"], "to": pk["cues"][-1]["id"]}
    for c in out["claims"]:
        if c["kind"] != "lecture":
            continue
        s = segs.get(c["segmentId"])
        c["cites"] = [{"from": s["cueFrom"], "to": s["cueTo"]}] if s and s["cueFrom"] else [whole]
    return out


def hits_of(checked: dict, front: dict) -> list[dict]:
    hits = [{"path": c["field"], "claim": c["id"], **x} for c in checked["claims"] for x in c["checks"]]
    return hits + checks.file_findings(front)


def score(findings: list[dict], hits: list[dict]) -> list[dict]:
    rows = []
    for f in findings:
        at = [h for h in hits if any(checks.path_matches(h["path"], w) for w in f["where"])]
        if f.get("category") == "omission":
            at = []  # only D10 coverage can see an omission, and it needs real citations
        toks = {checks.norm(t) for t in f.get("tokens") or []}
        cat = f.get("category")
        strict = [h for h in at if cat in DOMAIN.get(h["check"], ())
                  or (h["check"] in TOKEN_CHECKS and checks.norm(h.get("token") or "") in toks)]
        incidental = [h for h in at if h["level"] == "drop" and h not in strict]
        rows.append({"id": f["id"], "severity": f["severity"], "category": cat,
                     "strict": _labels(strict), "incidental": [] if strict else _labels(incidental), "loose": _labels(at)})
    return rows


def _labels(hits: list[dict]) -> list[str]:
    return sorted({f"{h['check']}:{h['code']}" + (f"({h['token']})" if h.get("token") else "") for h in hits})


def summarize(rows: list[dict], claims: list[dict], unlabeled_flagged: int) -> dict:
    by_sev = {s: {"total": 0, "strict": 0, "incidental": 0, "loose": 0} for s in SEVERITIES}
    reasons: Counter = Counter()
    for r in rows:
        b = by_sev[r["severity"]]
        b["total"] += 1
        b["strict"] += bool(r["strict"])
        b["incidental"] += bool(r["incidental"])
        b["loose"] += bool(r["loose"])
        for x in {x.split("(")[0] for x in r["strict"]}:  # findings per check, not hits
            reasons[x] += 1
    return {
        "findings": len(rows),
        "strictCaught": sum(bool(r["strict"]) for r in rows),
        "incidentalOnly": sum(bool(r["incidental"]) for r in rows),
        "looseCaught": sum(bool(r["loose"]) for r in rows),
        "bySeverity": by_sev,
        "strictByCheck": dict(sorted(reasons.items())),
        "missed": [r["id"] for r in rows if not r["strict"]],
        "claims": len(claims),
        "claimsFlagged": sum(bool(c["checks"]) for c in claims),
        "claimsDropped": sum(c["status"] == "dropped" for c in claims),
        "claimsAlertOnly": sum(c["status"] != "dropped" and bool(c["checks"]) for c in claims),
        "flaggedOutsideAnyFinding": unlabeled_flagged,
    }


MODES = ("segment-cite", "as-is")


def run(commit: str, root: Path | None = None) -> dict | None:
    """Full harness. Returns None (caller skips) when the failed files or transcripts are not on this machine."""
    labels = load_labels(commit)
    work = (root or config.RAW_DIR) / "work" / "regression" / commit
    inputs = []
    for lid, lec in sorted(labels["lectures"].items()):
        fp = failure_path(commit, lec["path"], root)
        try:
            pk = pack.load(lid, root)
        except pack.PackError:
            return None
        if not fp.exists():
            return None
        inputs.append((lid, pk, *split_front(fp.read_text())))

    work.mkdir(parents=True, exist_ok=True)
    report = {"commit": commit, "labels": f"{LABELS_DIR.name}/{commit}.yaml", "modes": {}}
    for mode in MODES:
        rows, claims, unlabeled = [], [], 0
        for lid, pk, front, body in inputs:
            led = decompose(front, body)
            led["transcriptSha256"] = pk["transcriptSha256"]
            if errs := ledger.validate(led):
                raise ValueError(f"{lid}: decomposed ledger invalid: {errs[:3]}")
            if mode == "segment-cite":
                led, cfg = cite_segments(led, pk), checks.Config(max_ranges=None, max_range_sec=None)
            else:
                cfg = checks.Config()
            checked = checks.run(led, pk, cfg, front=front)
            (work / f"claims-{lid}-{mode}.json").write_text(ledger.dump(checked))
            fs = [f for f in labels["findings"] if f["lecture"] == lid]
            rows += score(fs, hits_of(checked, front))
            claims += checked["claims"]
            wheres = [w for f in fs for w in f["where"]]
            unlabeled += sum(1 for c in checked["claims"] if c["checks"] and not any(checks.path_matches(c["field"], w) for w in wheres))
        report["modes"][mode] = {"summary": summarize(rows, claims, unlabeled), "findings": rows}
    (work / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=1, sort_keys=True) + "\n")
    report["workDir"] = str(work)
    return report


def format_report(rep: dict) -> str:
    lines = [f"lecture-regress {rep['commit']} ({rep['labels']})"]
    for mode, body in rep["modes"].items():
        s = body["summary"]
        sev = " / ".join(f"{k} {v['strict']}/{v['total']}" for k, v in s["bySeverity"].items())
        lines.append(f"[{mode}] findings {s['findings']}: strict caught {s['strictCaught']} ({sev}), "
                     f"missed {s['findings'] - s['strictCaught']} (of which dropped incidentally {s['incidentalOnly']}), "
                     f"loose {s['looseCaught']}")
        lines.append(f"  strict by check: {s['strictByCheck']}")
        lines.append(f"  claims {s['claims']}: flagged {s['claimsFlagged']} (dropped {s['claimsDropped']}, alert only "
                     f"{s['claimsAlertOnly']}), flagged at a location with no finding {s['flaggedOutsideAnyFinding']}")
        if mode == "segment-cite":
            lines.append(f"  missed: {', '.join(s['missed'])}")
            for r in body["findings"]:
                if r["strict"]:
                    lines.append(f"  caught {r['id']:8} {r['severity']:4} {r['category']:17} {', '.join(r['strict'])}")
    lines.append(f"artifacts: {rep.get('workDir', '')}")
    return "\n".join(lines)


def judge_hits(judged: dict) -> list[dict]:
    return [{"path": c["field"], "claim": c["id"], "check": "J1", "code": r, "level": "drop"}
            for c in judged["claims"] if c["status"] == "dropped" and c.get("judges")
            for r in c["dropReasons"] if r.startswith("judge")]


def run_judged(commit: str, segments: list[str], runner: "judge.AiRunner | None", max_calls: int,
               estimate_only: bool = False, root: Path | None = None) -> dict | None:
    """segment-cite regression on chosen segments, deterministic checks vs. checks + two judges.

    Only findings that have at least one claim in the chosen segments are scored, so both numbers
    are over the same subset. `estimate_only` plans the calls and makes none.
    """
    labels = load_labels(commit)
    want = set(segments)
    work = (root or config.RAW_DIR) / "work" / "regression" / commit
    lids = sorted({s.rsplit("-s", 1)[0] for s in want})
    unknown = [lid for lid in lids if lid not in labels["lectures"]]
    if unknown:
        raise ValueError(f"segments of unlabelled lectures: {unknown}")
    prepared, batches = [], 0
    for lid in lids:
        fp = failure_path(commit, labels["lectures"][lid]["path"], root)
        try:
            pk = pack.load(lid, root)
        except pack.PackError:
            return None
        if not fp.exists():
            return None
        front, body = split_front(fp.read_text())
        led = decompose(front, body)
        led["transcriptSha256"] = pk["transcriptSha256"]
        checked = checks.run(cite_segments(led, pk), pk, checks.Config(max_ranges=None, max_range_sec=None), front=front)
        batches += len(judge.plan(checked, pk, segments=want, root=root))
        prepared.append((lid, pk, front, checked))
    if estimate_only:
        return {"estimate": batches}
    if batches > max_calls:
        raise judge.BudgetError(f"{batches} calls needed > budget {max_calls}; raise --max-calls or narrow --segments")

    total = judge.Stats()
    rows_det, rows_j, claims = [], [], []
    for lid, pk, front, checked in prepared:
        # Both caps are global across lectures: successes and failures each stop at max_calls.
        judged, st = judge.run(checked, pk, runner, max_calls - total.ok, segments=want, root=root,
                               max_failures=max(max_calls, 1) - total.failed)
        total.ok += st.ok
        total.failed += st.failed
        total.cached += st.cached
        total.calls += st.calls
        work.mkdir(parents=True, exist_ok=True)
        (work / f"claims-{lid}-judged.json").write_text(ledger.dump(judged))
        in_scope = [c for c in judged["claims"] if c["segmentId"] in want]
        fs = [f for f in labels["findings"] if f["lecture"] == lid and f.get("category") != "omission"
              and any(checks.path_matches(c["field"], w) for c in in_scope for w in f["where"])]
        det = [h for h in hits_of(checked, front) if _in(h, in_scope)]
        rows_det += score(fs, det)
        rows_j += score(fs, det + judge_hits(judged))
        wheres = [w for f in labels["findings"] if f["lecture"] == lid for w in f["where"]]
        for c in in_scope:
            claims.append({**c, "_labelled": any(checks.path_matches(c["field"], w) for w in wheres)})

    def caught(rows):
        return {"strict": sum(bool(r["strict"]) for r in rows),
                **{k: f"{sum(bool(r['strict']) for r in rows if r['severity'] == k)}/{sum(r['severity'] == k for r in rows)}" for k in SEVERITIES}}

    judged_claims = [c for c in claims if c.get("judges") or c["status"] == "judge-failed"]
    rep = {
        "commit": commit, "segments": sorted(want), "promptId": judge.PROMPT_ID,
        "judges": sorted({f"{j.role}:{j.family}" for _, _, _, c in prepared for j in judge.judges_for(c)}),
        "findingsInScope": len(rows_det),
        "deterministic": caught(rows_det), "withJudges": caught(rows_j),
        "newlyCaught": sorted(r["id"] for r, d in zip(rows_j, rows_det) if r["strict"] and not d["strict"]),
        "stillMissed": sorted(r["id"] for r in rows_j if not r["strict"]),
        "claims": {
            "inScope": len(claims),
            "droppedDeterministic": sum(c["status"] == "dropped" and not c.get("judges") for c in claims),
            "judged": len(judged_claims),
            "kept": sum(c["status"] == "kept" for c in claims),
            "droppedByJudges": sum(c["status"] == "dropped" and bool(c.get("judges")) for c in claims),
            "judgeFailed": sum(c["status"] == "judge-failed" for c in claims),
            "disagree": sum("judges-disagree" in c.get("dropReasons", []) for c in claims),
            "keptAtLabelledLocation": sum(c["status"] == "kept" and c["_labelled"] for c in claims),
            "judgeDroppedOutsideAnyFinding": sum(c["status"] == "dropped" and bool(c.get("judges")) and not c["_labelled"] for c in claims),
        },
        "calls": {"ok": total.ok, "failed": total.failed, "cachedAnswers": total.cached, "detail": total.calls},
    }
    (work / "report-judged.json").write_text(json.dumps(rep, ensure_ascii=False, indent=1, sort_keys=True) + "\n")
    rep["workDir"] = str(work)
    return rep


def _in(hit: dict, claims: list[dict]) -> bool:
    if "claim" in hit:
        return any(c["id"] == hit["claim"] for c in claims)
    return any(checks.path_matches(c["field"], hit["path"]) or checks.path_matches(hit["path"], c["field"]) for c in claims)


def format_judged(rep: dict) -> str:
    c, k = rep["claims"], rep["calls"]
    return "\n".join([
        f"lecture-regress --judge {rep['commit']} segments {', '.join(rep['segments'])} ({rep['promptId']}, judges {', '.join(rep['judges'])})",
        f"  findings in scope {rep['findingsInScope']}: deterministic strict {rep['deterministic']} -> with judges {rep['withJudges']}",
        f"  newly caught: {', '.join(rep['newlyCaught']) or '-'}",
        f"  still missed: {', '.join(rep['stillMissed']) or '-'}",
        f"  claims {c['inScope']}: dropped by checks {c['droppedDeterministic']}, judged {c['judged']} -> kept {c['kept']}, "
        f"dropped {c['droppedByJudges']} (judges disagree {c['disagree']}), judge-failed {c['judgeFailed']}",
        f"  kept at a labelled location {c['keptAtLabelledLocation']}, judge-dropped where no finding {c['judgeDroppedOutsideAnyFinding']}",
        f"  calls ok {k['ok']}, failed {k['failed']} (not charged), cached answers reused {k['cachedAnswers']}",
        f"artifacts: {rep.get('workDir', '')}",
    ])
