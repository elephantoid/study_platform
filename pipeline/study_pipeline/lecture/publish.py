"""Machine publish gate (`ingest lecture-publish`), owner decision 2026-12-10.

The owner publishes pipeline lectures without reading them: a lecture whose machine checks all pass gets
`review.by: human, verdict: pass` with the delegation written into `reasons`. The bar is the pipeline's
own, not lower. Every gate below is fail-closed:

  G1 no unfinished claim   every judgeable lecture claim is kept or dropped; none pending / judge-failed
                           (a quota-cut run must not publish what it has not judged).
  G2 xreview HIGH 0        the cross review (P5) of exactly this ledger exists and has no HIGH finding.
  G3 canaries caught       a few deliberately wrong sentences (number doubled, term swapped, negated),
                           made from kept claims, are judged by the same two judges; every one must end
                           not kept. Measures that the judges still catch errors on this lecture. The
                           canaries live only in the work report, never in the ledger or the page.
  G4 file is this ledger   the lecture file equals a re-render of the ledger (no hand edits, no stale file).

  G5 numbers match       no kept claim carries a D5 alert (a number not in its cited cues ±60 s). Numbers,
                           units and counts are compared deterministically before trusting a paraphrase
                           judgement (owner checklist). D4 term alerts are reported, not gating: ASR
                           spellings make them noisy and there is no slide text to cross-check against.

Reported, not gating: coverage per chapter (kept sentences; empty chapters are flagged), because
sentence checks only see what was written, not what was left out.
"""

import json
import re
from pathlib import Path

from .. import config
from . import judge, render, xreview

PROMPT_NOTE = "lecture-publish@1"
DELEGATION = ("주인 위임 2026-12-10: 기계 검수(xreview HIGH 0) 통과를 주인 승인으로 갈음, 사람이 본문을 읽지 않음")
CANARY_PER_KIND = 2
NEGATIONS = (("있다.", "없다."), ("한다.", "하지 않는다."), ("된다.", "되지 않는다."), ("수 있다.", "수 없다."))
_NUM = re.compile(r"(?<![\w.])(\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?")
_TERM = re.compile(r"[A-Za-z][A-Za-z0-9-]{3,}")


def _judgeable(c: dict) -> bool:
    return c["kind"] == "lecture" and any("from" in x for x in c["cites"])


def unfinished(ledger: dict) -> list[str]:
    return [c["id"] for c in ledger["claims"] if _judgeable(c) and c["status"] in ("pending", "judge-failed")]


def _excerpt_words(pack: dict, claim: dict) -> str:
    return " ".join(c["t"] for c in judge.excerpt_cues(pack, [claim])).lower()


def canaries(ledger: dict, pack: dict) -> list[dict]:
    """Deterministic wrong variants of kept claims: number doubled, an English term swapped for one from
    another chapter that the cited excerpt does not contain, a predicate negated. Spread over the lecture."""
    kept = [c for c in ledger["claims"] if c["status"] == "kept" and _judgeable(c)]
    terms = [(c["segmentId"], t) for c in kept for t in _TERM.findall(c["textKo"])]
    out, used = [], set()

    def add(src, text, kind):
        if text != src["textKo"] and src["id"] not in used:
            used.add(src["id"])
            n = len(out) + 1
            out.append({**{k: src[k] for k in ("segmentId", "field", "kind", "cites", "order")},
                        "id": f"{ledger['lectureId']}-canary{n:02d}", "textKo": text, "status": "pending",
                        "canary": {"kind": kind, "of": src["id"]}})

    step = max(1, len(kept) // (3 * CANARY_PER_KIND + 1))
    spread = kept[::step] + [c for i, c in enumerate(kept) if i % step]
    for kind in ("number", "term", "negation"):
        n0 = len(out)
        for c in spread:
            if len(out) - n0 >= CANARY_PER_KIND:
                break
            t = c["textKo"]
            if kind == "number" and (m := _NUM.search(t)):
                v = int(m.group(1).replace(",", ""))
                new = f"{v * 2 if v else 5:,}" if "," in m.group(1) else str(v * 2 if v else 5)
                add(c, t[:m.start(1)] + new + t[m.end(1):], kind)
            elif kind == "term" and (mine := _TERM.findall(t)):
                ex = _excerpt_words(pack, c)
                other = next((w for s, w in terms if s != c["segmentId"] and w.lower() not in ex
                              and w.lower() not in t.lower()), None)
                if other:
                    add(c, t.replace(mine[0], other, 1), kind)
            elif kind == "negation":
                for a, b in NEGATIONS:
                    if t.endswith(a) and not t.endswith(b):
                        add(c, t[: -len(a)] + b, kind)
                        break
    return out


def alerts(ledger: dict, check: str) -> list[dict]:
    return [{"id": c["id"], "token": f.get("token")} for c in ledger["claims"] if c["status"] == "kept"
            for f in c.get("checks") or [] if f.get("check") == check and f.get("level") == "alert"]


def coverage(ledger: dict, pack: dict, titles: dict[str, str]) -> list[dict]:
    rows = []
    for s in pack["segments"]:
        cs = [c for c in ledger["claims"] if c["segmentId"] == s["id"]]
        k = [c for c in cs if c["status"] == "kept"]
        rows.append({"segmentId": s["id"], "title": titles.get(s["id"], ""), "claims": len(cs), "kept": len(k),
                     "keptSummary": sum("/summaryKo/" in c["field"] for c in k), "empty": not k})
    return rows


def out_path(lecture_id: str, ledger_sha: str, root: Path | None = None) -> Path:
    return (root or config.RAW_DIR) / "work" / lecture_id / "publish" / f"{ledger_sha[:12]}.json"


def xreview_result(ledger: dict, pack: dict, root: Path | None = None) -> dict | None:
    rev = xreview.reviewer_for(ledger)
    p = xreview.out_path(ledger["lectureId"], xreview.cache_key(rev, ledger, pack), root)
    return json.loads(p.read_text()) if p.exists() else None


def excluded_by_xreview(ledger: dict) -> list[dict]:
    """Sentences the cross review rated HIGH that left the body with no rewrite after them (owner 2026-12-15:
    after one more repair, a sentence still HIGH is excluded and the review record says so)."""
    rewritten = {c.get("repairOf") for c in ledger["claims"]}  # only the end of a rewrite chain counts
    return [{"id": c["id"], "why": c.get("xreviewWhy", "")} for c in ledger["claims"]
            if c["status"] == "dropped" and c["id"] not in rewritten
            and any(r.split(":")[0] == "xreview-high" for r in c.get("dropReasons") or [])]


def review_block(at: str, report: dict) -> dict:
    g = report["gates"]
    reasons = [DELEGATION,
               f"기계 검수: 미판정 0, xreview HIGH 0 ({g['xreview']['reviewer']}), "
               f"canary {g['canary']['caught']}/{g['canary']['total']} 검출, 파일=원장 렌더 일치"]
    if ex := report.get("excluded"):
        reasons.append("교차 검수 HIGH 가 고쳐 쓴 뒤에도 남아 본문에서 뺀 문장 "
                       + ", ".join(f"{e['id'].rsplit('-', 2)[-2]}-{e['id'].rsplit('-', 1)[-1]}" for e in ex)
                       + ": " + " / ".join(e["why"] for e in ex))
    return {"by": "human", "model": "machine-gate " + PROMPT_NOTE, "verdict": "pass", "reasons": reasons, "at": at}


def with_review(front: dict, review: dict) -> dict:
    out = {}
    for k, v in front.items():
        if k == "review":
            continue
        out[k] = "reviewed" if k == "status" else v
        if k == "generation":
            out["review"] = review
    return out

