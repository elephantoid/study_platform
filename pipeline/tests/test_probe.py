"""`rubric.criteria[].probeKo` (CONTRACT §3.1): schema shape and the ingest check that a probe does not say the criterion."""

import json

import jsonschema

from study_pipeline import check
from study_pipeline.config import SCHEMA

S = json.loads(SCHEMA.read_text())
RUBRIC = jsonschema.Draft202012Validator({**S, "$ref": "#/$defs/rubric"})

BODY = "## 문제\n\n읽기가 많은 서비스에 캐시를 어떻게 두겠습니까?\n\n## 해설\n\nTTL 만료와 쓰기 시 무효화"


def rubric(probe: str) -> dict:
    return {
        "mustHave": ["x"],
        "criteria": [
            {"id": "c1", "desc": "TTL 만료 시점을 설명한다", "points": 4, "probeKo": probe},
            {"id": "c2", "desc": "쓰기 시 무효화를 설명한다", "points": 3},
        ],
        "modelAnswerKo": "a",
    }


def test_probe_is_an_optional_non_empty_string():
    assert list(RUBRIC.iter_errors(rubric("오래된 값은 언제 버리나요?"))) == []
    assert list(RUBRIC.iter_errors(rubric("")))
    r = rubric("x")
    del r["criteria"][0]["probeKo"]
    assert list(RUBRIC.iter_errors(r)) == []


def test_a_probe_that_points_without_saying_passes():
    assert check.probe_errors({"rubric": rubric("오래된 값은 언제 버리나요?")}, BODY) == []


def test_a_probe_that_reads_its_criterion_out_fails():
    errs = check.probe_errors({"rubric": rubric("TTL만료 시점은 언제인가요?")}, BODY)
    assert errs and "c1 probeKo repeats c1" in errs[0]


def test_a_probe_may_not_give_away_another_criterion():
    errs = check.probe_errors({"rubric": rubric("쓰기 시 무효화는 어떻게 하나요?")}, BODY)
    assert errs and "repeats c2" in errs[0]


def test_words_the_main_question_shows_are_no_leak():
    body = "## 문제\n\nTTL 만료 시점을 어떻게 정하겠습니까?\n\n## 해설\n\n..."
    assert check.probe_errors({"rubric": rubric("TTL 만료 시점, 어떤 기준으로 정하나요?")}, body) == []
