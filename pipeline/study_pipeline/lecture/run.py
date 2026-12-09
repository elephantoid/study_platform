"""`ingest lecture-run`: draft -> deterministic checks -> two judges, every stage kept as JSON.

Stage files go to RAW_DIR/work/<lectureId>/run/<key>/ (never committed; they hold no transcript text,
but the work tree does):
  draft.json    the drafter's ledger (api or paste)
  checked.json  after lecture-check (D1–D11)
  judged.json   after the judges
  report.json   counts, reasons, calls
<key> hashes the draft source (prompt version + drafter + chapters, or the pasted file), so a re-run
with the same inputs lands in the same folder and costs no calls: drafts and judgments are cached.
"""

import hashlib
import json
import math
from collections import Counter
from pathlib import Path

from .. import config
from . import checks, draft, judge, ledger, pack, paste


def run_key(lecture_id: str, source: str, only: set[str] | None) -> str:
    return hashlib.sha256(json.dumps([lecture_id, source, sorted(only or [])]).encode()).hexdigest()[:12]


def estimate(pk: dict, only: set[str] | None, drafter: draft.Drafter = draft.DEFAULT_DRAFTER,
             root: Path | None = None) -> dict:
    """Before any call. Cached chapters: exact judge batches still needed. Uncached: upper bound (sentence cap)."""
    groups = draft.plan(pk, drafter, only, root)
    todo = {s["id"] for g in groups for s in g}
    cap = sum(draft.SUMMARY_SENTENCES + draft.note_cap(s) for s in draft.segments_of(pk, only) if s["id"] in todo)
    judge_calls = 2 * math.ceil(cap / judge.MAX_BATCH)
    done = {s["id"] for s in draft.segments_of(pk, only)} - todo
    if done:
        led, _ = draft.run(pk, None, 0, drafter, only=only, root=root, cached_only=True)  # no calls
        led["claims"] = [c for c in led["claims"] if c["segmentId"] in done]
        judge_calls += len(judge.plan(checks.run(led, pk), pk, segments=done, root=root))
    return {"draft": len(groups), "judgeUpperBound": judge_calls, "total": len(groups) + judge_calls}


def summarize(judged: dict, checked: dict) -> dict:
    claims = judged["claims"]
    status = Counter(c["status"] for c in claims)
    det = Counter(r for c in checked["claims"] for r in c.get("dropReasons", []))
    jr = Counter(r for c in claims if c.get("judges") for r in c.get("dropReasons", []))
    pairs = Counter("+".join(sorted(f"{j['family']}:{j['verdict']}" for j in c["judges"]))
                    for c in claims if len(c.get("judges") or []) == 2)
    return {
        "claims": len(claims), "status": dict(sorted(status.items())),
        "droppedByChecks": sum(1 for c in checked["claims"] if c["status"] == "dropped"),
        "checkDropReasons": dict(det.most_common()),
        "judgeDropReasons": dict(jr.most_common()),
        "verdictPairs": dict(pairs.most_common()),
        "alerts": dict(Counter(x["code"] for c in checked["claims"] for x in c["checks"] if x["level"] == "alert").most_common()),
    }


def run(lecture_id: str, runner: judge.AiRunner | None, max_calls: int, only: set[str] | None = None,
        paste_file: Path | None = None, root: Path | None = None, front: dict | None = None,
        drafter: draft.Drafter | None = None) -> dict:
    pk = pack.load(lecture_id, root)
    if paste_file is not None:
        text = paste_file.read_text()
        source = "paste:" + hashlib.sha256(text.encode()).hexdigest()
    else:
        d = drafter or draft.choose(pk, runner, only, root)
        if d is None:
            raise judge.BudgetError("every drafter pool (agy, codex, claude) is full; wait for the 5-hour window")
        source = f"api:{draft.PROMPT_ID}:{d.role}:{d.expect}:{d.effort}"
    out = (root or config.RAW_DIR) / "work" / lecture_id / "run" / run_key(lecture_id, source, only)
    out.mkdir(parents=True, exist_ok=True)

    if paste_file is not None:
        led, dst = paste.to_ledger(text, pk), draft.Stats()
        if only:
            led["claims"] = [c for c in led["claims"] if c["segmentId"] in only]
    else:
        est = estimate(pk, only, d, root=root)
        if est["total"] > max_calls:
            raise judge.BudgetError(f"estimate {est['total']} calls (draft {est['draft']}, judges ≤ {est['judgeUpperBound']}) "
                                    f"> budget {max_calls}; narrow --segments or raise --max-calls")
        led, dst = draft.run(pk, runner, max_calls, d, only=only, root=root)
    _write(out / "draft.json", led)

    checked = checks.run(led, pk, front=front)
    _write(out / "checked.json", checked)
    judged, jst = judge.run(checked, pk, runner, max_calls - dst.ok, segments=only, root=root,
                            max_failures=max(max_calls, 1) - dst.failed)
    _write(out / "judged.json", judged)

    report = {
        "lectureId": lecture_id, "source": source.split(":")[0], "segments": sorted(only) if only else "all",
        "draftPromptId": led["draft"].get("promptId"), "judgePromptId": judge.PROMPT_ID,
        "drafter": {k: led["draft"].get(k) for k in ("by", "family", "role", "model", "via")},
        "judges": [f"{j.role}:{j.family}" for j in judge.judges_for(led)],
        **summarize(judged, checked),
        "draftTruncated": dst.truncated,
        "calls": {"draftOk": dst.ok, "draftFailed": dst.failed, "draftCachedChapters": dst.cached,
                  "draftFailedChapters": dst.failedSegments, "judgeOk": jst.ok, "judgeFailed": jst.failed,
                  "judgeCachedAnswers": jst.cached, "detail": dst.calls + jst.calls},
    }
    _write(out / "report.json", report)
    report["dir"] = str(out)
    return report


def _write(p: Path, obj: dict) -> None:
    p.write_text(ledger.dump(obj))


def format_report(r: dict) -> str:
    c = r["calls"]
    return "\n".join([
        f"lecture-run {r['lectureId']} [{r['source']}] segments {r['segments']}",
        f"  drafter {r['drafter']['family']} ({r['drafter']['model']}, {r['draftPromptId']}); judges {', '.join(r['judges'])} ({r['judgePromptId']})",
        f"  claims {r['claims']}: {r['status']}",
        f"  dropped by checks {r['droppedByChecks']}: {r['checkDropReasons']}",
        f"  judge drop reasons: {r['judgeDropReasons']}",
        f"  verdict pairs: {r['verdictPairs']}",
        f"  calls: draft ok {c['draftOk']} failed {c['draftFailed']} cached chapters {c['draftCachedChapters']}; "
        f"judge ok {c['judgeOk']} failed {c['judgeFailed']} cached answers {c['judgeCachedAnswers']}",
        *([f"  draft failed chapters: {c['draftFailedChapters']}"] if c["draftFailedChapters"] else []),
        f"  -> {r['dir']}",
    ])
