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
