"""J2 repair: dropped sentences rewritten to what their lines state, then judged again. Fake `ai`."""

import json

from study_pipeline.lecture import checks, draft, judge, ledger, repair

from test_lecture import S1, S2, claim, led
from test_lecture_draft import pk, raw_dir  # noqa: F401
from test_lecture_judge import fake_ai  # noqa: F401


def dropped(n, seg, reasons, text="일부만 맞는 문장이다."):
    c = claim(text, seg=seg, n=n, cites=(("c0002", "c0003"),) if seg == S1 else (("c0010", "c0011"),))
    c.update(status="dropped", dropReasons=reasons,
             judges=[{"family": "google", "model": "g", "verdict": "partial", "why": "숫자가 없다"},
                     {"family": "openai", "model": "o", "verdict": "partial", "why": "일부만"}])
    return c


def source(pk):  # noqa: F811
    l_ = led(pk, dropped(1, S1, ["judge-partial"]), dropped(2, S2, ["judge-partial", "judges-disagree"]),
             dropped(3, S1, ["judge-partial"], text="NULL 근거가 전혀 없다."),
             {**claim("인용 없음.", n=4, cites=()), "status": "dropped", "dropReasons": ["no-citation"]})
    l_["draft"]["family"] = "anthropic"
    return l_


def test_candidates_skip_unrepairable_drops(pk):  # noqa: F811
    ids = [c["id"] for c in repair.candidates(source(pk))]
    assert ids == [f"{S1}-k001", f"{S2}-k002", f"{S1}-k003"]  # no-citation is not repairable
    assert len(repair.batches(source(pk))) == 1  # spans both segments


def test_repair_then_judge_keeps_only_what_passes(pk, raw_dir):  # noqa: F811
    src = source(pk)
    fixed, st = repair.run(src, pk, judge.AiRunner(), 1, draft.DRAFT_ROUTES)
    assert st.ok == 1 and raw_dir() == ["review"]  # one Sonnet call (drafter family)
    new = [c for c in fixed["claims"] if c.get("repairOf")]
    assert [(c["id"], c["repairOf"], c["textKo"]) for c in new] == [
        (f"{S1}-k5001", f"{S1}-k001", "고친 문장이다."), (f"{S2}-k5002", f"{S2}-k002", "고친 문장이다.")]  # NULL -> no rewrite
    assert all(c["status"] == "dropped" for c in fixed["claims"] if not c.get("repairOf"))
    judged, jst = judge.run(checks.run(fixed, pk), pk, judge.AiRunner(), 2)
    assert ledger.validate(judged) == []
    assert {c["id"]: c["status"] for c in judged["claims"] if c.get("repairOf")} == {f"{S1}-k5001": "kept", f"{S2}-k5002": "kept"}
    again, st2 = repair.run(src, pk, judge.AiRunner(), 0, draft.DRAFT_ROUTES)  # cached: no call, same rewrites
    assert st2.ok == 0 and [c["textKo"] for c in again["claims"] if c.get("repairOf")] == ["고친 문장이다."] * 2


def test_repair_keeps_the_drafter_family(pk, raw_dir, monkeypatch):  # noqa: F811
    monkeypatch.setenv("FAKE_AI_STAT", "  agy-claude   5시간 24/24   주간 0/120\n  codex        5시간 0/40   주간 0/240\n"
                                       "  claude-max   5시간 0/16   주간 0/80")
    fixed, _ = repair.run(source(pk), pk, judge.AiRunner(), 1, draft.DRAFT_ROUTES)
    assert "plan" not in raw_dir()  # codex would change the family; agy full -> claude route
    assert [r.who.family for r in repair.routes_for(source(pk), draft.DRAFT_ROUTES)] == ["anthropic", "anthropic"]
    assert json.dumps(fixed, ensure_ascii=False).count("repairOf") == 2


def test_xreview_high_drops_and_repairs_only_those_with_the_reviewer_reason(pk, raw_dir):  # noqa: F811
    """A cross-review HIGH sentence was kept by both judges; repair gets the reviewer's reason, not theirs,
    and the judge drops already in the ledger are not touched (owner: rewrite only the HIGH sentences)."""
    src = source(pk)
    ok = claim("두 판정자가 맞다고 한 문장이다.", seg=S2, n=5, cites=(("c0010", "c0011"),))
    ok.update(status="kept", judges=[{"family": "google", "model": "g", "verdict": "supported", "why": "맞다"},
                                     {"family": "openai", "model": "o", "verdict": "supported", "why": "맞다"}])
    src["claims"].append(ok)
    xr = {"reviewer": "codex/x", "counts": {"HIGH": 1, "MED": 0, "LOW": 0},
          "findings": [{"id": ok["id"], "severity": "HIGH", "why": "비율의 분모를 잘못 읽게 한다"},
                       {"id": f"{S1}-k001", "severity": "MED", "why": "무관"}]}
    out, only = repair.drop_xreview_high(src, xr)
    assert only == {ok["id"]}
    c = next(x for x in out["claims"] if x["id"] == ok["id"])
    assert (c["status"], c["dropReasons"], c["xreviewWhy"]) == ("dropped", ["xreview-high: codex/x"], "비율의 분모를 잘못 읽게 한다")
    assert ledger.validate(out) == []
    assert [x["id"] for x in repair.candidates(out, only)] == [ok["id"]]
    assert len(repair.candidates(out)) == 4  # without `only` the judge drops are candidates too
    p = repair.render_prompt(repair.batches(out, only)[0], pk)
    assert "reviewers: 비율의 분모를 잘못 읽게 한다\n" in p
    fixed, st = repair.run(out, pk, judge.AiRunner(), 1, draft.DRAFT_ROUTES, only=only)
    assert st.ok == 1 and [x["repairOf"] for x in fixed["claims"] if x.get("repairOf")] == [ok["id"]]
    rechecked, _ = judge.run(checks.run(fixed, pk), pk, judge.AiRunner(), 2)  # status recomputed: kept again
    assert next(x for x in rechecked["claims"] if x["id"] == ok["id"])["status"] == "kept"
    final = repair.restore_xreview_drops(out, rechecked)  # so lecture-repair applies the drop once more
    assert next(x for x in final["claims"] if x["id"] == ok["id"])["status"] == "dropped"


def test_a_rewrite_flagged_high_by_the_cross_review_is_rewritten_once_more(pk, raw_dir):  # noqa: F811
    """Owner 2026-12-15: a rewrite that the cross review still rates HIGH gets one more rewrite (new id
    k5000+n, repairOf = the rewrite). Judge drops of rewrites stay final; the CLI caps it at one round."""
    src = source(pk)
    fixed, _ = repair.run(src, pk, judge.AiRunner(), 1, draft.DRAFT_ROUTES)
    judged, _ = judge.run(checks.run(fixed, pk), pk, judge.AiRunner(), 2)
    rid = f"{S1}-k5001"
    assert next(c for c in judged["claims"] if c["id"] == rid)["status"] == "kept"
    assert repair.candidates(judged) == []  # kept rewrites and repaired originals are not candidates
    xr = {"reviewer": "codex/x", "counts": {"HIGH": 1, "MED": 0, "LOW": 0},
          "findings": [{"id": rid, "severity": "HIGH", "why": "단위를 잘못 풀었다"}]}
    out, only = repair.drop_xreview_high(judged, xr)
    assert [c["id"] for c in repair.candidates(out, only)] == [rid]
    again, st = repair.run(out, pk, judge.AiRunner(), 1, draft.DRAFT_ROUTES, only=only)
    assert st.ok == 1 and [(c["id"], c["repairOf"]) for c in again["claims"] if c.get("repairOf") == rid] == [(f"{S1}-k10001", rid)]
    assert ledger.validate(again) == []
    # the second round's re-check must not bring back the first round's drops (L02 2026-12-15: kept 100 -> 111)
    first = {"reviewer": "codex/x", "counts": {"HIGH": 1, "MED": 0, "LOW": 0},
             "findings": [{"id": f"{S2}-k5002", "severity": "HIGH", "why": "처음 검수"}]}
    r1, _ = repair.drop_xreview_high(judged, first)
    r2, only2 = repair.drop_xreview_high(r1, xr)
    rechecked, _ = judge.run(checks.run(r2, pk), pk, judge.AiRunner(), 2)
    assert {c["id"] for c in rechecked["claims"] if c["status"] == "dropped"} & {rid, f"{S2}-k5002"} == set()  # the bug
    final = repair.restore_xreview_drops(r2, rechecked)
    assert {c["id"]: c["status"] for c in final["claims"] if c["id"] in (rid, f"{S2}-k5002")} == {rid: "dropped", f"{S2}-k5002": "dropped"}


def test_still_high_after_repair_is_excluded_and_named_in_the_review_record(pk, raw_dir):  # noqa: F811
    from study_pipeline.lecture import publish
    src = source(pk)
    fixed, _ = repair.run(src, pk, judge.AiRunner(), 1, draft.DRAFT_ROUTES)
    judged, _ = judge.run(checks.run(fixed, pk), pk, judge.AiRunner(), 2)
    rid = f"{S1}-k5001"
    xr = {"reviewer": "codex/x", "counts": {"HIGH": 1, "MED": 0, "LOW": 0},
          "findings": [{"id": rid, "severity": "HIGH", "why": "단위를 잘못 풀었다"}]}
    out, _ = repair.drop_xreview_high(judged, xr)  # what --no-rewrite writes
    assert publish.excluded_by_xreview(out) == [{"id": rid, "why": "단위를 잘못 풀었다"}]  # not its original k001
    rep = {"gates": {"xreview": {"reviewer": "codex/x"}, "canary": {"caught": 6, "total": 6}},
           "excluded": publish.excluded_by_xreview(out)}
    assert publish.review_block("2026-12-15", rep)["reasons"][-1].endswith("s01-k5001: 단위를 잘못 풀었다")
    assert len(publish.review_block("2026-12-15", {**rep, "excluded": []})["reasons"]) == 2
