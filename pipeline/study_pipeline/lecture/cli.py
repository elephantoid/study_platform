"""`ingest lecture-pack | lecture-check | lecture-regress`. Deterministic: same inputs, same files."""

import hashlib
import sys
from collections import Counter
from pathlib import Path

from .. import config
from ..check import split_front
from . import checks, ledger, pack, regress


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


def cmd_regress(commit: str, fetch: bool) -> int:
    labels = regress.load_labels(commit)
    if fetch:
        for p in regress.fetch(commit, labels):
            print(f"lecture-regress: fetched {p}")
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
    return cmd_regress(args.commit, args.fetch)
