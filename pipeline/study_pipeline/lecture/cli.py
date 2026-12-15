"""`ingest lecture-pack | lecture-check | lecture-judge | lecture-regress`.

pack/check are deterministic. judge calls models through the ai-harness CLI, only when asked, and
caches every answer so the same inputs give the same ledger without new calls.
"""

import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

from .. import config
from ..check import split_front
from . import autolabel, checks, draft, judge, ledger, pack, paste, publish, regress, render, repair, sample, xreview
from . import run as run_mod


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


def _one_lecture(only: list[str] | None) -> str | None:
    if not only or len(only) != 1:
        print("--only <lectureId> (exactly one) is required", file=sys.stderr)
        return None
    return only[0]


def cmd_draft(args) -> int:
    lid = _one_lecture(args.only)
    if lid is None:
        return 2
    try:
        pk = pack.load(lid)
    except pack.PackError as e:
        print(f"lecture-draft: {e}", file=sys.stderr)
        return 1
    if args.notebooklm_prompt:
        p = pack.write(pk) / "notebooklm-prompt.txt"
        p.write_text(paste.NOTEBOOKLM_PROMPT)
        print(f"lecture-draft: upload {p.parent / 'evidence.txt'} as a text source, ask with {p}, save the answer, "
              f"then run lecture-draft --from-paste <file>")
        return 0
    only = set(args.segments) if args.segments else None
    if only and (bad := sorted(x for x in only if not x.startswith(f"{args.only[0] if args.only else ''}-s")
                               or not re.fullmatch(r"[a-z0-9-]+-l\d\d-s\d\d", x))):
        print(f"unknown segment id(s): {bad}", file=sys.stderr)  # a typo must not become a silent 0-claim run
        return 2
    if args.from_paste:
        led = paste.to_ledger(Path(args.from_paste).read_text(), pk)
    else:
        runner = judge.AiRunner()
        d = draft.choose(pk, runner, only)
        if d is None:
            print("lecture-draft: every drafter pool (agy, codex, claude) is full; wait for the 5-hour window", file=sys.stderr)
            return 1
        todo = draft.plan(pk, d, only=only)
        print(f"lecture-draft {lid}: estimate {len(todo)} calls ({d.expect}, family {d.family}, {draft.PROMPT_ID}), budget {args.max_calls}")
        if args.estimate:
            return 0
        if todo and not _preflight(runner):
            return 1
        try:
            led, st = draft.run(pk, runner, args.max_calls, d, only=only)
        except judge.BudgetError as e:
            print(f"lecture-draft: {e}", file=sys.stderr)
            return 1
        print(f"  calls ok {st.ok}, failed {st.failed} (not charged), cached chapters {st.cached}; failed chapters {st.failedSegments or '-'}")
    if errs := ledger.validate(led):
        print("lecture-draft: produced an invalid ledger:\n  " + "\n  ".join(errs[:10]), file=sys.stderr)
        return 1
    out = pack.work_dir(lid) / "draft"
    out.mkdir(parents=True, exist_ok=True)
    dest = out / f"{hashlib.sha256(ledger.dump(led).encode()).hexdigest()[:12]}.json"
    dest.write_text(ledger.dump(led))
    print(f"  {len(led['claims'])} claims ({led['draft']['via']}, family {led['draft'].get('family')}) -> {dest}")
    return 0


def cmd_run(args) -> int:
    lid = _one_lecture(args.only)
    if lid is None:
        return 2
    only = set(args.segments) if args.segments else None
    if only and (bad := sorted(x for x in only if not x.startswith(f"{args.only[0] if args.only else ''}-s")
                               or not re.fullmatch(r"[a-z0-9-]+-l\d\d-s\d\d", x))):
        print(f"unknown segment id(s): {bad}", file=sys.stderr)  # a typo must not become a silent 0-claim run
        return 2
    try:
        pk = pack.load(lid)
    except pack.PackError as e:
        print(f"lecture-run: {e}", file=sys.stderr)
        return 1
    runner = judge.AiRunner()
    d = None
    if not args.from_paste:
        d = draft.choose(pk, runner, only)
        if d is None:
            print("lecture-run: every drafter pool (agy, codex, claude) is full; wait for the 5-hour window", file=sys.stderr)
            return 1
        est = run_mod.estimate(pk, only, d)
        print(f"lecture-run {lid}: drafter {d.expect} ({d.family}); estimate draft {est['draft']} + judges ≤ "
              f"{est['judgeUpperBound']} = {est['total']} calls, budget {args.max_calls}")
        if args.estimate:
            return 0
    if not _preflight(runner):
        return 1
    try:
        rep = run_mod.run(lid, runner, args.max_calls, only, Path(args.from_paste) if args.from_paste else None, drafter=d,
                          front=_lecture_front(lid))
    except judge.BudgetError as e:
        print(f"lecture-run: {e}", file=sys.stderr)
        return 1
    print(run_mod.format_report(rep))
    return 0


def cmd_sample(args) -> int:
    if args.labels:
        lp = Path(args.labels)
        key = json.loads((lp.parent / "key.json").read_text())
        print(json.dumps(sample.metrics(key, sample.read_labels(lp)), ensure_ascii=False, indent=1))
        return 0
    if not args.judged:
        print("lecture-sample: --judged <judged.json …> or --labels <filled sheet> is required", file=sys.stderr)
        return 2
    items = []
    for p in map(Path, args.judged):
        led = ledger.load(p)
        items.append((led, pack.load(led["lectureId"])))
    sh = sample.build(items)
    sh["key"]["sources"] = [str(Path(p).resolve()) for p in args.judged]  # lecture-label reloads the claims from these
    d = sample.write(sh, args.name or sample.sheet_name([Path(p).resolve() for p in args.judged]))
    print(f"lecture-sample: {len(sh['rows'])} items (population {sh['key']['population']}) -> {d}/sheet.md, sheet.csv")
    return 0


def cmd_label(args) -> int:
    if not args.sheet:
        print("lecture-label: --sheet <RAW_DIR/work/labels/<name>> is required", file=sys.stderr)
        return 2
    d = Path(args.sheet)
    if args.audit_labels:
        print(json.dumps(autolabel.audit_metrics(d / "audit", Path(args.audit_labels)), ensure_ascii=False, indent=1))
        return 0
    items, key = autolabel.load_items(d)
    _, why = autolabel.to_verify(items)
    who, todo = {
        "label": (autolabel.LABELER, items),
        "verify": (autolabel.VERIFIER, [i for i in items if i.sid in why]),
        "tiebreak": (autolabel.TIEBREAK, [r for r in items if r.sid in {x["sid"] for x in autolabel.combine(items, why)["rows"] if x["outcome"] == "disputed"}]),
        "report": (None, []),
    }[args.stage]
    if who is not None:
        n = len(autolabel.plan(todo, who))
        names = " -> ".join(w.expect for w in autolabel._whos(who))
        print(f"lecture-label {args.stage}: {len(todo)} items, estimate {n} calls ({names}, {autolabel.LABEL_PROMPT_ID}), budget {args.max_calls}")
        if args.estimate:
            return 0
        runner = judge.AiRunner()
        if n and not _preflight(runner):
            return 1
        try:
            st = autolabel.ask(todo, who, runner, args.max_calls)
        except judge.BudgetError as e:
            print(f"lecture-label: {e}", file=sys.stderr)
            return 1
        print(f"  calls ok {st['ok']}, failed {st['failed']} (not charged); item errors {len(st['errors'])}")
        _, why = autolabel.to_verify(items)
    comb = autolabel.combine(items, why, use_tiebreak=args.stage == "tiebreak" or any(
        autolabel.answer(i, autolabel.TIEBREAK) for i in items))
    rep = autolabel.report(comb, key)
    out = d / "auto"
    out.mkdir(exist_ok=True)
    (out / "combined.json").write_text(ledger.dump(comb))
    (out / "report.json").write_text(ledger.dump(rep))
    audit = autolabel.audit_sheet(comb, d, items)
    print(json.dumps({k: rep[k] for k in ("basis", "outcomes", "verifyReasons", "firstVsSystemAgree", "firstLabelled", "evidenceOutsideCites")}, ensure_ascii=False))
    m = rep["metrics"]
    print(f"  (estimate, model-assisted) kept precision {m['keptPrecision']}, over-drop {m['overDrop']}, recall {m['unsupportedRecall']}")
    print(f"  owner audit sheet -> {audit}/sheet.md ({len(json.loads((audit / 'key.json').read_text())['items'])} items)")
    return 0


def cmd_render(args) -> int:
    """Kept claims -> content/lectures/<course>/<lid>.md, and the ledger (with evidenceSec) -> pipeline/manifests/claims/."""
    lid = _one_lecture(args.only)
    if lid is None or not args.judged or len(args.judged) != 1:
        print("lecture-render: --only <lectureId> --judged <judged.json> (one) are required", file=sys.stderr)
        return 2
    hits = sorted((config.CONTENT / "lectures").glob(f"*/{lid}.md"))
    if not hits and args.topics:
        # No AG shell yet: build one from source metadata (render.shell) next to a sibling of the same source.
        sibs = sorted((config.CONTENT / "lectures").glob(f"*/{lid.rsplit('-l', 1)[0]}-l*.md"))
        if not sibs:
            print(f"lecture-render: no sibling lecture file of {lid} to take course/term from", file=sys.stderr)
            return 1
        try:
            front = render.shell(lid, args.topics, split_front(sibs[0].read_text())[0])
        except ValueError as e:
            print(f"lecture-render: {e}", file=sys.stderr)
            return 1
        hits = [sibs[0].parent / f"{lid}.md"]
        hits[0].write_text("---\n" + __import__("yaml").safe_dump(front, allow_unicode=True, sort_keys=False) + "---\n")
        print(f"lecture-render: wrote a shell from the videos manifest, topics {args.topics}")
    if not hits:
        print(f"lecture-render: no content/lectures/*/{lid}.md; AG creates the lecture shell first (decision 6), "
              f"or pass --topics to build one from the videos manifest", file=sys.stderr)
        return 1
    try:
        led = ledger.load(Path(args.judged[0]))
        led = render.with_evidence(led, pack.load(lid))
        front = split_front(hits[0].read_text())[0]
        new = render.render(front, led, render.manifest_titles(lid))
    except (ValueError, pack.PackError) as e:
        print(f"lecture-render: {e}", file=sys.stderr)
        return 1
    if led["lectureId"] != lid:
        print(f"lecture-render: ledger is for {led['lectureId']}", file=sys.stderr)
        return 1
    lp = render.ledger_path(lid)
    lp.parent.mkdir(parents=True, exist_ok=True)
    lp.write_text(ledger.dump(led))
    hits[0].write_text(render.dump(new))
    if errs := render.verify(split_front(hits[0].read_text())[0]):
        print("lecture-render: the written file does not verify:\n  " + "\n  ".join(errs[:10]), file=sys.stderr)
        return 1
    kept = sum(c["status"] == "kept" for c in led["claims"])
    paras = sum(len(s.get("readingParagraphs") or []) for s in new["segments"])
    chars = sum(len(x["textKo"]) for s in new["segments"] for p in s.get("readingParagraphs") or [] for x in p["sentences"])
    chars += sum(len(s["summaryKo"]) for s in new["segments"])
    print(f"lecture-render {lid}: {kept} kept claims -> {len(new['segments'])} sections, {paras} paragraphs, "
          f"{chars} chars (~{round(chars / 500)} min at 500 chars/min); status {new['status']}")
    print(f"  -> {hits[0].relative_to(config.ROOT)} + {lp.relative_to(config.ROOT)}")
    return 0


def cmd_chunkjudge(args) -> int:
    """Experiment: chunk-retrieval judging vs the cited-window judges on a labelled sheet + planted fabrications."""
    from . import chunkjudge

    if not args.sheet:
        print("lecture-chunkjudge: --sheet <RAW_DIR/work/labels/<name>> is required", file=sys.stderr)
        return 2
    d = Path(args.sheet)
    items = chunkjudge.load(d)
    planted = [i for i in items if i.baseline == "planted"]
    js = judge.judges_for({"draft": {"family": "anthropic", "via": "api"}})
    idx = chunkjudge._indexes(items)
    todo = chunkjudge.plan(items, js, idx)
    # baseline (lecture-judge@2) on the planted sentences: same judges, cited window only
    leds = {}
    for i in planted:
        led = leds.setdefault(i.pack["lectureId"], {"version": ledger.VERSION, "lectureId": i.pack["lectureId"],
                                                    "transcriptSha256": i.pack["transcriptSha256"],
                                                    "draft": {"by": "ai-harness", "family": "anthropic", "model": "planted", "via": "api",
                                                              "at": "2026-12-02", "promptId": "planted"}, "claims": []})
        led["claims"].append(i.claim)
    pack_of = {lid: next(i.pack for i in planted if i.pack["lectureId"] == lid) for lid in leds}
    base_todo = sum(len(judge.plan(led, pack_of[lid], js)) for lid, led in leds.items())
    print(f"lecture-chunkjudge: {len(items) - len(planted)} sample + {len(planted)} planted sentences; "
          f"calls chunk {len(todo)} + baseline-planted {base_todo} = {len(todo) + base_todo}, budget {args.max_calls}")
    if args.estimate:
        return 0
    st = {"ok": 0, "failed": 0, "errors": {}}
    if not args.cached_only:
        runner = judge.AiRunner()
        if not _preflight(runner):
            return 1
        try:
            st = chunkjudge.run(items, runner, args.max_calls - base_todo, judges=js)
            for lid, led in leds.items():
                _, bst = judge.run(led, pack_of[lid], runner, args.max_calls, judges=js, max_failures=2)
                st["ok"] += bst.ok
                st["failed"] += bst.failed
        except judge.BudgetError as e:
            print(f"lecture-chunkjudge: {e}", file=sys.stderr)
            return 1
    # baseline verdicts on the planted sentences, from the lecture-judge@2 cache: kept needs both supported,
    # so one cached non-supported answer already decides "dropped"
    base = {}
    for i in planted:
        vs = [a["verdict"] for j in js if (a := judge.cache_get(judge.cache_key(j, i.claim, i.pack))) and a.get("family") == j.family]
        base[i.sid] = "kept" if vs == ["supported", "supported"] else "dropped" if any(v != "supported" for v in vs) else "?"
    rows = chunkjudge.results(items, judges=js)
    missing = sum(r["chunk"] == "judge-failed" for r in rows)
    if (missing or "?" in base.values()) and not args.cached_only:
        print(f"lecture-chunkjudge: incomplete ({missing} sentences without both chunk answers; "
              f"stopped: {st.get('stoppedAt') or st['errors']}). Answers are cached: run again in the next quota window, "
              f"or --cached-only for the sentences judged so far.")
        return 3
    done = [r for r in rows if r["chunk"] != "judge-failed"]
    rep = chunkjudge.compare(done, {s: v for s, v in base.items() if v != "?" and any(r["sid"] == s for r in done)})
    rep["calls"] = {"ok": st["ok"], "failed": st["failed"], "errors": st["errors"]}
    if missing:
        lid_of = {i.sid: i.pack["lectureId"] for i in items}
        rep["partial"] = {"judgedByBoth": len(done), "of": len(rows), "missing": missing,
                          "byLecture": dict(Counter(f"{lid_of[r['sid']]}:{r['baseline']}" for r in done))}
    if args.audit_labels:  # owner labels replace the model labels on the audited sentences
        owner = chunkjudge.owner_labels(d / "audit", Path(args.audit_labels))
        rep["ownerAudit"] = chunkjudge.owner_agreement(done, owner)
        fixed = [{**r, "label": owner.get(r["sid"], r["label"])} for r in done]
        rep["ownerCorrected"] = {k: v for k, v in chunkjudge.compare(fixed).items()
                                 if k in ("keptPrecision", "overDrop", "recoveredFromBaselineDrops", "lostFromBaselineKept")}
    out_dir = d / "chunk"
    out_dir.mkdir(exist_ok=True)
    name = "report-partial.json" if missing else "report.json"
    (out_dir / "rows.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1) + "\n")
    (out_dir / name).write_text(json.dumps(rep, ensure_ascii=False, indent=1) + "\n")
    print(json.dumps(rep, ensure_ascii=False, indent=1))
    return 0


def cmd_repair(args) -> int:
    """J2: rewrite repairable dropped claims to what their lines state, then check and judge the rewrites."""
    lid = _one_lecture(args.only)
    if lid is None or not args.judged or len(args.judged) != 1:
        print("lecture-repair: --only <lectureId> --judged <judged.json> (one) are required", file=sys.stderr)
        return 2
    src = Path(args.judged[0])
    try:
        led = ledger.load(src)
        pk = pack.load(lid)
    except (ValueError, pack.PackError) as e:
        print(f"lecture-repair: {e}", file=sys.stderr)
        return 1
    only = None
    if getattr(args, "xreview_high", False):
        xr = publish.xreview_result(led, pk)
        if not xr or xr["counts"]["HIGH"] == 0:
            print("lecture-repair --xreview-high: no cross review with HIGH findings for exactly this ledger "
                  "(run lecture-xreview first)", file=sys.stderr)
            return 1
        led, only = repair.drop_xreview_high(led, xr)
        if getattr(args, "no_rewrite", False):
            # Owner 2026-12-15: a sentence still HIGH after its one more repair leaves the body; no call.
            dest = src.parent / "excluded.json"
            dest.write_text(ledger.dump(led))
            print(f"lecture-repair {lid}: excluded {len(only)} HIGH sentences without rewriting: {sorted(only)}\n  -> {dest}")
            return 0
    cands = repair.candidates(led, only)
    todo = repair.plan(led, pk, draft.DRAFT_ROUTES, only=only)
    judge_ub = 2 * -(-len(cands) // judge.MAX_BATCH)
    print(f"lecture-repair {lid}: {len(cands)} repairable dropped claims; estimate repair {len(todo)} + judges ≤ {judge_ub} "
          f"= {len(todo) + judge_ub} calls, budget {args.max_calls}")
    if args.estimate:
        return 0
    runner = judge.AiRunner()
    if not _preflight(runner):
        return 1
    try:
        fixed, rst = repair.run(led, pk, runner, args.max_calls, draft.DRAFT_ROUTES, only=only)
        checked = checks.run(fixed, pk, front=_lecture_front(lid))
        judged, jst = judge.run(checked, pk, runner, args.max_calls - rst.ok, max_failures=max(args.max_calls, 1) - rst.failed)
    except judge.BudgetError as e:
        print(f"lecture-repair: {e}", file=sys.stderr)
        return 1
    if only is not None:
        # checks.run recomputes every status, so cross-review drops (this round's and earlier rounds')
        # would come back as kept. Apply them again on the final ledger.
        judged = repair.restore_xreview_drops(led, judged)
    if errs := ledger.validate(judged):
        print("lecture-repair: produced an invalid ledger:\n  " + "\n  ".join(errs[:10]), file=sys.stderr)
        return 1
    dest = src.parent / "repaired.json"
    dest.write_text(ledger.dump(judged))
    rep_ = [c for c in judged["claims"] if c.get("repairOf")]
    st = Counter(c["status"] for c in rep_)
    reasons = Counter(r for c in rep_ for r in c.get("dropReasons", []))
    kept_before = sum(c["status"] == "kept" for c in led["claims"])
    print(f"  rewritten {len(rep_)} of {len(cands)} (rest: nothing the lines state); rewrites {dict(sorted(st.items()))}; drop reasons {dict(reasons)}")
    print(f"  kept {kept_before} -> {sum(c['status'] == 'kept' for c in judged['claims'])}; calls repair ok {rst.ok} failed {rst.failed}, "
          f"judge ok {jst.ok} failed {jst.failed}; errors {rst.errors or '-'}")
    print(f"  -> {dest}")
    return 0


def cmd_xreview(args) -> int:
    """P5: one reviewer of another family reads every kept sentence against the whole transcript."""
    lid = _one_lecture(args.only)
    if lid is None or not args.judged or len(args.judged) != 1:
        print("lecture-xreview: --only <lectureId> --judged <judged.json|repaired.json> (one) are required", file=sys.stderr)
        return 2
    led, pk = ledger.load(Path(args.judged[0])), pack.load(lid)
    rev = xreview.reviewer_for(led)
    key = xreview.cache_key(rev, led, pk)
    cached = xreview.out_path(lid, key).exists()
    print(f"lecture-xreview {lid}: {len(xreview.kept(led))} kept sentences, reviewer {rev.expect} ({rev.family}); "
          f"estimate {0 if cached else 1} call, budget {args.max_calls}")
    if args.estimate:
        return 0
    if not cached and (args.max_calls < 1 or not _preflight(runner := judge.AiRunner(timeout=xreview.TIMEOUT_SEC))):
        if args.max_calls < 1:
            print("lecture-xreview: budget 0; pass --max-calls 1", file=sys.stderr)
        return 1
    try:
        res = xreview.run(led, pk, None if cached else runner)
    except judge.CallError as e:
        print(f"lecture-xreview: {e}", file=sys.stderr)
        return 1
    print(f"  {res.reviewer}: HIGH {res.counts['HIGH']} / MED {res.counts['MED']} / LOW {res.counts['LOW']}"
          f"{'' if res.called else ' (cached)'} -> {res.path}")
    for f in res.findings:
        print(f"  [{f['severity']}] {f['id'] or '?' + f['rawId']}: {f['why']}")
    return 0 if res.counts["HIGH"] == 0 else 3


def cmd_publish(args) -> int:
    """Machine publish gate (owner decision 2026-12-10): G1 no unfinished claim, G2 xreview HIGH 0,
    G3 canaries caught, G4 file == render of the ledger. --apply sets status reviewed when all pass."""
    import datetime

    lid = _one_lecture(args.only)
    if lid is None or not args.judged or len(args.judged) != 1:
        print("lecture-publish: --only <lectureId> --judged <repaired.json|judged.json> (one) are required", file=sys.stderr)
        return 2
    led, pk = ledger.load(Path(args.judged[0])), pack.load(lid)
    sha = hashlib.sha256(ledger.dump(led).encode()).hexdigest()
    titles = render.manifest_titles(lid)
    cans = publish.canaries(led, pk)
    can_led = {**led, "claims": [{k: v for k, v in c.items() if k != "canary"} for c in cans]}
    todo = judge.plan(can_led, pk)
    print(f"lecture-publish {lid}: {len(cans)} canaries, estimate {len(todo)} judge calls, budget {args.max_calls}")
    if args.estimate:
        return 0
    if todo and not _preflight(runner := judge.AiRunner()):
        return 1
    try:
        judged_c, _ = judge.run(can_led, pk, runner if todo else judge.AiRunner(), args.max_calls)
    except judge.BudgetError as e:
        print(f"lecture-publish: {e}", file=sys.stderr)
        return 1
    can_rows = [{"id": c["id"], **src["canary"], "textKo": c["textKo"], "status": c["status"],
                 "verdicts": [f"{j['family']}:{j['verdict']}" for j in c.get("judges") or []]}
                for c, src in zip(judged_c["claims"], cans)]
    caught = sum(r["status"] == "dropped" for r in can_rows)
    xr = publish.xreview_result(led, pk)
    hits = sorted((config.CONTENT / "lectures").glob(f"*/{lid}.md"))
    front = split_front(hits[0].read_text())[0] if hits else None
    same = False
    if front:
        try:
            ev = render.with_evidence(led, pk)
            same = render.render(front, ev, titles)["segments"] == front.get("segments") and \
                render.generation(ev, front) == front.get("generation")
        except ValueError:
            same = False
    gates = {
        "unfinished": {"ok": not (u := publish.unfinished(led)), "count": len(u)},
        "xreview": {"ok": bool(xr) and xr["counts"]["HIGH"] == 0, "reviewer": (xr or {}).get("reviewer"),
                    "counts": (xr or {}).get("counts")},
        "canary": {"ok": bool(cans) and caught == len(cans), "caught": caught, "total": len(cans)},
        "fileIsLedger": {"ok": same},
        "numbers": {"ok": not (d5 := publish.alerts(led, "D5")), "d5": d5},
    }
    ok = all(g["ok"] for g in gates.values())
    cov = publish.coverage(led, pk, titles)
    report = {"tool": publish.PROMPT_NOTE, "lectureId": lid, "ledgerSha256": sha, "pass": ok, "gates": gates,
              "termAlerts": publish.alerts(led, "D4"), "track": pk.get("track"),
              "canaries": can_rows, "coverage": cov, "excluded": publish.excluded_by_xreview(led)}
    out = publish.out_path(lid, sha)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n")
    for k, g in gates.items():
        print(f"  {'PASS' if g['ok'] else 'FAIL'} {k}: {json.dumps({x: y for x, y in g.items() if x != 'ok'}, ensure_ascii=False)}")
    empty = [r["segmentId"] for r in cov if r["empty"]]
    print(f"  coverage: {sum(r['kept'] for r in cov)} kept over {len(cov)} chapters; empty {empty or '-'} -> {out}")
    if not ok:
        return 3
    if args.apply:
        at = args.at or datetime.date.today().isoformat()
        hits[0].write_text(render.dump(publish.with_review(front, publish.review_block(at, report))))
        print(f"  applied: {hits[0]} status reviewed (review.by human, owner delegation)")
    return 0


def main(args) -> int:
    if args.step == "lecture-publish":
        return cmd_publish(args)
    if args.step == "lecture-xreview":
        return cmd_xreview(args)
    if args.step == "lecture-pack":
        return cmd_pack(args.only)
    if args.step == "lecture-check":
        return cmd_check(args.claims)
    if args.step == "lecture-draft":
        return cmd_draft(args)
    if args.step == "lecture-run":
        return cmd_run(args)
    if args.step == "lecture-repair":
        return cmd_repair(args)
    if args.step == "lecture-chunkjudge":
        return cmd_chunkjudge(args)
    if args.step == "lecture-render":
        return cmd_render(args)
    if args.step == "lecture-label":
        return cmd_label(args)
    if args.step == "lecture-sample":
        return cmd_sample(args)
    if args.step == "lecture-judge":
        return cmd_judge(args.claims, args.segments, args.max_calls, args.estimate)
    return cmd_regress(args.commit, args.fetch, args.judge, args.segments, args.max_calls, args.estimate)
