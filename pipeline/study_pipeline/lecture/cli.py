"""`ingest lecture-pack | lecture-check | lecture-judge | lecture-regress`.

pack/check are deterministic. judge calls models through the ai-harness CLI, only when asked, and
caches every answer so the same inputs give the same ledger without new calls.
"""

import hashlib
import sys
from collections import Counter
from pathlib import Path

from .. import config
from ..check import split_front
from . import checks, judge, ledger, pack, regress


def _lecture_front(lecture_id: str) -> dict | None:
    """Read-only: the committed lecture file, for its syllabus deck (D6) and card timestamps (D3)."""
    hits = sorted((config.CONTENT / "lectures").glob(f"*/{lecture_id}.md"))
    return split_front(hits[0].read_text())[0] if hits else None


def cmd_pack(only: list[str] | None) -> int:
    ids = only or sorted(p.stem for p in (config.RAW_DIR / "yt").glob("*.json"))
    failed = False
    for lid in ids:
        try:
            pk = pack.build(pack.load_raw(lid))
        except pack.PackError as e:
            # Chapterless lectures are expected (AG splits them later); anything else is a failure.
            skip = "no segments" in str(e)
            print(f"lecture-pack {lid}: {'skip' if skip else 'FAILED'}: {e}", file=sys.stdout if skip else sys.stderr)
            failed |= not skip
            continue
        d = pack.write(pk)
        print(f"lecture-pack {lid}: {len(pk['cues'])} cues, {len(pk['segments'])} segments, "
              f"sha {pk['transcriptSha256'][:12]} -> {d}")
    return 1 if failed else 0


def cmd_check(claims_path: str | None) -> int:
    if not claims_path:
        print("lecture-check: --claims <ledger.json> is required", file=sys.stderr)
        return 2
    path = Path(claims_path)
    try:
        led = ledger.load(path)
        pk = pack.load(led["lectureId"])
    except (ValueError, pack.PackError) as e:
        print(f"lecture-check: {e}", file=sys.stderr)
        return 1
    front = _lecture_front(led["lectureId"])
    out = checks.run(led, pk, front=front)
    if errs := ledger.validate(out):  # our own output must stay valid
        print("lecture-check: produced an invalid ledger:\n  " + "\n  ".join(errs[:10]), file=sys.stderr)
        return 1
    d = pack.work_dir(led["lectureId"]) / "checks"
    d.mkdir(parents=True, exist_ok=True)
    dest = d / f"{hashlib.sha256(path.read_bytes()).hexdigest()[:12]}.json"
    dest.write_text(ledger.dump(out))
    cov = checks.coverage(out, pk)
    (d / f"{dest.stem}.coverage.json").write_text(ledger.dump({"segments": cov}))

    status = Counter(c["status"] for c in out["claims"])
    drops = Counter(r for c in out["claims"] for r in c.get("dropReasons", []))
    alerts = Counter(x["code"] for c in out["claims"] for x in c["checks"] if x["level"] == "alert")
    print(f"lecture-check {led['lectureId']}: {len(out['claims'])} claims, {dict(sorted(status.items()))}")
    print(f"  drop reasons: {dict(sorted(drops.items()))}")
    print(f"  alerts (to judges): {dict(sorted(alerts.items()))}")
    if front is None:
        print("  no lecture file in content/: no deck, so any slide number drops (D6)")
    else:
        for h in checks.file_findings(front):
            print(f"  file {h['level']}: {h['path']}: {h['code']}: {h['detail']}")
    low = [f"{r['segmentId'].rsplit('-', 1)[-1]} {r['ratio']:.0%}" for r in cov]
    print(f"  coverage (D10, cited cue share): {', '.join(low)}")
    print(f"  -> {dest}")
    return 0


def _preflight(runner: judge.AiRunner) -> bool:
    ok, msg = runner.doctor()
    if not ok:
        print(f"ai doctor failed; not calling any judge:\n{msg}", file=sys.stderr)
    return ok


def cmd_judge(claims_path: str | None, segments: list[str] | None, max_calls: int, estimate: bool) -> int:
    if not claims_path:
        print("lecture-judge: --claims <ledger.json> is required", file=sys.stderr)
        return 2
    path = Path(claims_path)
    try:
        led = ledger.load(path)
        pk = pack.load(led["lectureId"])
    except (ValueError, pack.PackError) as e:
        print(f"lecture-judge: {e}", file=sys.stderr)
        return 1
    checked = checks.run(led, pk, front=_lecture_front(led["lectureId"]))  # never judge what the checks drop
    want = set(segments) if segments else None
    todo = judge.plan(checked, pk, segments=want)
    print(f"lecture-judge {led['lectureId']}: estimate {len(todo)} calls "
          f"({', '.join(f'{j.role}/{j.family} {sum(1 for x, _ in todo if x == j)}' for j in judge.judges_for(checked))}), "
          f"drafter {led['draft']['by']}, budget {max_calls}")
    if estimate:
        return 0
    runner = judge.AiRunner()
    if todo and not _preflight(runner):
        return 1
    try:
        out, st = judge.run(checked, pk, runner, max_calls, segments=want)
    except judge.BudgetError as e:
        print(f"lecture-judge: {e}", file=sys.stderr)
        return 1
    if errs := ledger.validate(out):
        print("lecture-judge: produced an invalid ledger:\n  " + "\n  ".join(errs[:10]), file=sys.stderr)
        return 1
    d = pack.work_dir(led["lectureId"]) / "judged"
    d.mkdir(parents=True, exist_ok=True)
    dest = d / f"{hashlib.sha256(path.read_bytes()).hexdigest()[:12]}.json"
    dest.write_text(ledger.dump(out))
    status = Counter(c["status"] for c in out["claims"])
    print(f"  {dict(sorted(status.items()))}; calls ok {st.ok}, failed {st.failed} (not charged), cached answers {st.cached}")
    print(f"  -> {dest}")
    return 0


def cmd_regress(commit: str, fetch: bool, judged: bool = False, segments: list[str] | None = None,
                max_calls: int = 0, estimate: bool = False) -> int:
    labels = regress.load_labels(commit)
    if fetch:
        for p in regress.fetch(commit, labels):
            print(f"lecture-regress: fetched {p}")
    if judged:
        if not segments:
            print("lecture-regress --judge needs --segments <segmentId…> (keep it small)", file=sys.stderr)
            return 2
        est = regress.run_judged(commit, segments, None, max_calls, estimate_only=True)
        if est is None:
            print("lecture-regress: failed files or transcripts missing; run with --fetch", file=sys.stderr)
            return 1
        print(f"lecture-regress --judge: estimate {est['estimate']} calls, budget {max_calls}")
        if estimate:
            return 0
        runner = judge.AiRunner()
        if est["estimate"] and not _preflight(runner):
            return 1
        try:
            rep = regress.run_judged(commit, segments, runner, max_calls)
        except judge.BudgetError as e:
            print(f"lecture-regress: {e}", file=sys.stderr)
            return 1
        print(regress.format_judged(rep))
        return 0
    rep = regress.run(commit)
    if rep is None:
        print(f"lecture-regress: failed files or transcripts missing; run with --fetch and `ingest transcripts --only "
              f"{' '.join(sorted(labels['lectures']))}`", file=sys.stderr)
        return 1
    print(regress.format_report(rep))
    return 0


def main(args) -> int:
    if args.step == "lecture-pack":
        return cmd_pack(args.only)
    if args.step == "lecture-check":
        return cmd_check(args.claims)
    if args.step == "lecture-judge":
        return cmd_judge(args.claims, args.segments, args.max_calls, args.estimate)
    return cmd_regress(args.commit, args.fetch, args.judge, args.segments, args.max_calls, args.estimate)
