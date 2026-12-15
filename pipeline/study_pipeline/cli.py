import argparse
import json
import os
import sys
from pathlib import Path

from . import audit, calcverify, check, extract_interview, extract_notes, gate, repos, sources, transcripts, youtube
from .config import MANIFEST_DIR, PRIVATE_CONTENT
from .failguard import Aborted, FailGuard
from .lecture import cli as lecture_cli


def _read(name: str) -> dict:
    p = MANIFEST_DIR / name
    return json.loads(p.read_text()) if p.exists() else {}


def _write(name: str, data: dict) -> None:
    MANIFEST_DIR.mkdir(parents=True, exist_ok=True)
    (MANIFEST_DIR / name).write_text(json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n")


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="ingest")
    ap.add_argument(
        "step",
        choices=["audit", "repos", "videos", "transcripts", "extract", "check", "gate", "calc-verify", "all", "eip-coverage",
                 # Lecture grounding (docs/LECTURE_PIPELINE.md). Deterministic, never part of `all`.
                 "lecture-pack", "lecture-check", "lecture-draft", "lecture-judge", "lecture-run",
                 "lecture-regress", "lecture-sample", "lecture-label", "lecture-render", "lecture-repair", "lecture-chunkjudge", "lecture-xreview",
                 "lecture-publish"],
    )
    ap.add_argument("--refresh", action="store_true", help="re-fetch videos / transcripts already fetched")
    ap.add_argument("--only", nargs="*", help="transcripts: limit to these lectureIds or sourceIds")
    ap.add_argument("--require-transcripts", action="store_true", help="check: missing transcript is an error (local hook)")
    ap.add_argument("--base", help="gate: compare HEAD with this ref (CI); default compares the staged index (hook)")
    ap.add_argument("--claims", help="lecture-check: claims ledger JSON (lecture-claims@1)")
    ap.add_argument("--commit", default="ddf2e2e", help="lecture-regress: labelled commit (tests/fixtures/lecture_regression/<commit>.yaml)")
    ap.add_argument("--fetch", action="store_true", help="lecture-regress: first copy the failed files out of git history into RAW_DIR")
    ap.add_argument("--judge", action="store_true", help="lecture-regress: also run the two model judges on --segments")
    ap.add_argument("--segments", nargs="*", help="lecture-judge / lecture-regress --judge: only these segmentIds")
    ap.add_argument("--max-calls", type=int, default=0,
                    help="lecture-judge / regress --judge: budget of successful ai calls; the run refuses if the estimate is higher")
    ap.add_argument("--estimate", action="store_true", help="lecture-draft/judge/run, regress --judge: print the call estimate and stop")
    ap.add_argument("--from-paste", help="lecture-draft / lecture-run: read a pasted NotebookLM answer instead of calling a drafter")
    ap.add_argument("--notebooklm-prompt", action="store_true", help="lecture-draft: write the fixed NotebookLM prompt next to the pack and stop")
    ap.add_argument("--judged", nargs="*", help="lecture-sample: judged ledgers (lecture-run judged.json) to sample from")
    ap.add_argument("--labels", help="lecture-sample: a filled sheet.md / sheet.csv; prints precision and recall")
    ap.add_argument("--name", help="lecture-sample: sheet folder name under RAW_DIR/work/labels/")
    ap.add_argument("--sheet", help="lecture-label: a lecture-sample folder (with key.json)")
    ap.add_argument("--stage", choices=["label", "verify", "tiebreak", "report"], default="report",
                    help="lecture-label: label (cheap model) | verify (stronger model) | tiebreak (Opus on disputes) | report (no calls)")
    ap.add_argument("--root", help="calc-verify: content root holding questions/ and calc/, default the private overlay STUDY_PRIVATE_CONTENT_DIR (docs/EXAMS_FINANCE.md §8)")
    ap.add_argument("--topics", nargs="*", help="lecture-render: topicIds for a shell built from the videos manifest when no lecture file exists")
    ap.add_argument("--cached-only", action="store_true", help="lecture-chunkjudge: no calls; report the sentences both judges have answered (partial)")
    ap.add_argument("--audit-labels", help="lecture-label: the owner's filled audit/sheet.md or .csv; prints the model labels' error rate. lecture-chunkjudge: also compares both judges with the owner on the audited cards")
    ap.add_argument("--no-rewrite", action="store_true",
                    help="lecture-repair --xreview-high: only drop the HIGH sentences (-> excluded.json), no calls")
    ap.add_argument("--xreview-high", action="store_true",
                    help="lecture-repair: drop and rewrite only the HIGH sentences of this ledger's cross review (P5), not the judge drops")
    ap.add_argument("--apply", action="store_true", help="lecture-publish: when every gate passes, set status reviewed with the owner-delegation review block")
    ap.add_argument("--at", help="lecture-publish --apply: review date (YYYY-MM-DD), default today")
    args = ap.parse_args(argv)

    if args.step.startswith("lecture-"):
        return lecture_cli.main(args)

    if args.step == "check":
        errors, warnings = check.check(require_transcripts=args.require_transcripts, private=PRIVATE_CONTENT)
        for w in warnings[:20]:
            print("warn:", w)
        for e in errors:
            print("error:", e, file=sys.stderr)
        print(f"check: {len(errors)} errors, {len(warnings)} warnings")
        return 1 if errors else 0
    if args.step == "calc-verify":
        errors, n = calcverify.verify(Path(args.root).expanduser() if args.root else PRIVATE_CONTENT)
        for e in errors:
            print("error:", e, file=sys.stderr)
        print(f"calc-verify: {n} specs, {len(errors)} errors")
        return 1 if errors else 0
    if args.step == "eip-coverage":
        return check.print_coverage("eip-w-2027")
    if args.step == "gate":
        paths = gate.transitions(args.base)
        if not paths:
            print("gate: no published transitions")
            return 0
        if args.base is not None:
            ok = os.environ.get("PUBLISH_APPROVED") == "true"  # set by CI from the PR's publish-approved label
        else:
            ok = gate.confirm_on_tty(paths)
        print(f"gate: {len(paths)} file(s) become published: {'approved' if ok else 'NOT approved'}")
        for p in paths:
            print("  " + p)
        return 0 if ok else 1
    if args.step == "extract":
        topics = check.load_topics()
        for name, mod in (("interview", extract_interview), ("notes", extract_notes)):
            counts = mod.extract(topics)
            print(f"extract {name}:", counts, "total", sum(counts.values()))
        return 0

    srcs = sources.load()
    guard = FailGuard()
    failed = False
    try:
        audited: dict = {}
        if args.step in ("audit", "repos", "all"):
            # `repos` always re-audits first; downloads are gated on this run's result.
            audited = audit.audit(srcs, guard)
            _write("audit.json", audited)
            bad = {k: v["status"] for k, v in audited.items() if v["status"] != "ok"}
            print(f"audit: {len(audited)} repos, not ok: {bad or 'none'}")
            failed |= bool(bad)
        if args.step in ("repos", "all"):
            report = repos.fetch(srcs, guard, audited)
            print("repos:", {k: v.get("files", v["status"]) for k, v in report.items()})
            failed |= any(v["status"] == "failed" for v in report.values())
        if args.step in ("videos", "all"):
            manifest = _read("videos.json")
            try:
                youtube.scan(srcs, manifest, guard, refresh=args.refresh)
            finally:
                # Keep partial progress even when the guard aborts mid-scan.
                _write("videos.json", manifest)
            for sid, e in manifest.items():
                vids = e["videos"].values()
                print(
                    f"videos {sid}: {len(vids)} | captions {sum(bool(v.get('hasCaptions')) for v in vids)}"
                    f" | uploader mismatch {sum(v.get('uploaderOk') is False for v in vids)}"
                    f" | unavailable {sum('unavailable' in v for v in vids)}"
                    f" | errors {sum('error' in v for v in vids)}"
                )
                failed |= any("error" in v or v.get("uploaderOk") is False for v in vids)
        if args.step in ("transcripts", "all"):
            report = transcripts.fetch(_read("videos.json"), guard, refresh=args.refresh, only=set(args.only or []) or None)
            for lid, status in report.items():
                print(f"transcript {lid}: {status}")
            failed |= any(s.startswith("failed") for s in report.values())
    except Aborted as e:
        print(f"ABORTED: {e}", file=sys.stderr)
        return 2
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
