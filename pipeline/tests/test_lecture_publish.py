"""Machine publish gate (owner decision 2026-12-10): fail-closed gates and canaries. No model calls."""

import json

import pytest

from study_pipeline.lecture import judge, pack, publish

from test_lecture import FIX, LID, S1, S2, claim, led
from test_lecture_judge import fake_ai  # noqa: F401  (fixture)


@pytest.fixture
def pk():
    return pack.build(json.loads((FIX / f"{LID}.json").read_text()))


def kept(text, n, seg=S1):
    return claim(text, n=n, seg=seg, status="kept")


def test_unfinished_claims_fail_closed(pk):
    ledger_ = led(pk, kept("에이전트는 도구를 쓴다.", 1), claim("판정 전이다.", n=2, status="judge-failed",
                                                              judgeErrors=["x"]))
    assert publish.unfinished(ledger_) == [f"{S1}-k002"]


def test_canaries_are_deterministic_wrong_variants(pk):
    ledger_ = led(pk, kept("구성 요소는 5가지이고 Planner 가 있다.", 1), kept("에이전트는 메모리를 쓸 수 있다.", 2),
                  kept("Toolformer 는 도구를 고른다.", 3, seg=S2))
    a, b = publish.canaries(ledger_, pk), publish.canaries(ledger_, pk)
    assert a == b and a
    by_kind = {c["canary"]["kind"]: c["textKo"] for c in a}
    assert "10가지" in by_kind["number"]
    assert by_kind["negation"].endswith("수 없다.")
    assert all(c["status"] == "pending" and "canary" in c for c in a)
    assert len({c["canary"]["of"] for c in a}) == len(a)  # one canary per source sentence


def test_canary_judging_catches_unsupported(pk, fake_ai):  # noqa: F811
    c = claim("NOPE 틀린 문장이다.", n=1)
    out, _ = judge.run(led(pk, c), pk, judge.AiRunner(), max_calls=2)
    assert out["claims"][0]["status"] == "dropped"  # caught


def test_review_block_goes_after_generation_and_sets_reviewed():
    front = {"id": LID, "status": "draft", "generation": {"by": "pipeline"}, "segments": []}
    rep = {"gates": {"xreview": {"reviewer": "codex/gpt-6.2-sol"}, "canary": {"caught": 6, "total": 6}}}
    out = publish.with_review(front, publish.review_block("2026-12-10", rep))
    assert list(out) == ["id", "status", "generation", "review", "segments"] and out["status"] == "reviewed"
    assert out["review"]["by"] == "human" and out["review"]["reasons"][0] == publish.DELEGATION
