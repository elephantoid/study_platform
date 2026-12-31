"""Interview-track card contract (CONTRACT §3.6): schema rules and the ingest check rules on scopeRefs cards."""

import json

import jsonschema
import pytest

from study_pipeline import check
from study_pipeline.config import SCHEMA

S = json.loads(SCHEMA.read_text())
V = jsonschema.Draft202012Validator({**S, "$ref": "#/$defs/question"})


def errors(obj: dict) -> list[str]:
    return [e.message for e in V.iter_errors(obj)]


FU = [{"id": f"q1-f{i}", "order": i, "promptMd": "p", "hintKo": "h", "rubricKeywords": ["k"],
       "modelAnswerKo": "a", "maxScore": 10} for i in (1, 2, 3)]
RUBRIC = {"mustHave": ["x"], "criteria": [{"id": "c1", "desc": "d", "points": 10}], "modelAnswerKo": "a"}
Q = {
    "id": "q1", "topicId": "system-design", "sourceId": "interview-original", "type": "concept",
    "difficulty": "intermediate", "roles": ["mle", "rs"], "status": "draft", "reviewTarget": {"cardId": "c0"},
    "generation": {"by": "claude-code", "model": "claude-opus-5-5", "at": "2026-12-31"},
    "scopeRefs": ["sd-cache"], "coreAnswerKo": "가" * 120, "pitfalls": ["캐시 무효화를 잊는다"],
    "references": [{"title": "System Design Primer: Cache", "url": "https://github.com/donnemartin/system-design-primer"}],
    "rubric": RUBRIC, "followUps": FU,
}
BODY = "## 문제\n\n캐시 전략을 설명하세요.\n\n## 해설\n\n본문"


def test_complete_interview_card_is_valid():
    assert errors(Q) == []


@pytest.mark.parametrize("field", ["coreAnswerKo", "pitfalls", "references", "rubric", "followUps"])
def test_scope_cards_require_every_acceptance_field(field):
    assert errors({k: v for k, v in Q.items() if k != field})


@pytest.mark.parametrize("n", [79, 251])
def test_core_answer_is_about_thirty_seconds(n):
    assert errors({**Q, "coreAnswerKo": "가" * n})


def test_mcq_and_exam_track_cannot_carry_scope_refs():
    assert errors({**Q, "type": "mcq", "choices": ["a", "b"], "answerIndex": 0})
    assert errors({**Q, "roles": ["eip"]})


@pytest.mark.parametrize("field,value", [
    ("coreAnswerKo", "가" * 120), ("pitfalls", ["x"]),
    ("references", [{"title": "t", "url": "https://a.b"}]),
    ("coding", {"pattern": "p", "problems": [{"title": "t", "selfMade": True, "keyIdea": "k", "time": "O(n)", "space": "O(1)"}]}),
])
def test_new_fields_only_with_scope_refs(field, value):
    legacy = {k: v for k, v in Q.items() if k not in ("scopeRefs", "coreAnswerKo", "pitfalls", "references")}
    assert errors(legacy) == []
    assert errors({**legacy, field: value})


def test_reference_urls_must_be_https():
    assert errors({**Q, "references": [{"title": "t", "url": "http://a.b"}]})


def test_external_problem_needs_a_link():
    prob = {"title": "Two Sum", "selfMade": False, "keyIdea": "해시", "time": "O(n)", "space": "O(n)"}
    card = {**Q, "topicId": "algorithm", "scopeRefs": ["c-array-hash"], "coding": {"pattern": "해시", "problems": [prob]}}
    assert errors(card)
    assert errors({**card, "coding": {"pattern": "해시", "problems": [{**prob, "url": "https://leetcode.com/problems/two-sum/"}]}}) == []


# --- ingest check rules (manifest-backed) ---

def test_manifest_is_consistent_with_topics():
    assert check.interview_manifest_errors(check.load_topics()) == []
    m = check.interview_manifest()
    assert {d["id"] for d in m["domains"]} == {"coding", "cs", "sd", "ml", "mlsd", "llm"}
    assert sum(len(d["topics"]) for d in m["domains"]) == 89


def test_valid_card_passes_check_rules():
    assert check.interview_errors(Q, BODY) == []


def test_unknown_scope_ref_and_wrong_topic():
    assert any("not in" in e for e in check.interview_errors({**Q, "scopeRefs": ["sd-nope"]}, BODY))
    assert any("is not a sd topic" in e for e in check.interview_errors({**Q, "topicId": "network"}, BODY))


def test_deep_answer_section_required():
    assert any("해설" in e for e in check.interview_errors(Q, "## 문제\n\n질문"))


DESIGN = "## 문제\n\n설계하세요.\n\n## 해설\n\n### 요구사항\n\na\n\n### 추정\n\nb\n\n### 설계\n\nc\n\n### 병목\n\nd\n\n### 트레이드오프\n\ne\n"


def test_design_case_needs_all_five_sections():
    card = {**Q, "type": "open", "scopeRefs": ["sd-cases"]}
    assert check.interview_errors(card, DESIGN) == []
    assert any("### 병목" in e for e in check.interview_errors(card, DESIGN.replace("### 병목", "### 병목들")))


def test_design_case_sections_keep_their_order():
    card = {**Q, "type": "open", "scopeRefs": ["sd-cases"]}
    swapped = DESIGN.replace("### 요구사항", "### TMP").replace("### 추정", "### 요구사항").replace("### TMP", "### 추정")
    assert any("in this order" in e for e in check.interview_errors(card, swapped))


def test_coding_block_goes_with_pattern_topics():
    prob = {"title": "t", "selfMade": True, "keyIdea": "k", "time": "O(n)", "space": "O(1)"}
    card = {**Q, "topicId": "algorithm", "scopeRefs": ["c-two-pointer"]}
    assert any("needs a coding block" in e for e in check.interview_errors(card, BODY))
    assert check.interview_errors({**card, "coding": {"pattern": "p", "problems": [prob]}}, BODY) == []
    assert any("coding block" in e for e in check.interview_errors({**Q, "coding": {"pattern": "p", "problems": [prob]}}, BODY))


def test_legacy_cards_are_untouched():
    legacy = {k: v for k, v in Q.items() if k not in ("scopeRefs", "coreAnswerKo", "pitfalls", "references")}
    assert check.interview_errors(legacy, "## 문제\n\nq") == []


def test_coverage_counts_first_ref_of_visible_cards():
    cards = [Q, {**Q, "scopeRefs": ["sd-cache", "sd-lb"]}, {**Q, "hidden": {"reason": "r"}}, {k: v for k, v in Q.items() if k != "scopeRefs"}]
    cov = check.interview_coverage(cards)
    assert cov["sd-cache"] == 2 and cov["sd-lb"] == 0


def test_report_lists_every_domain_and_gap():
    lines, gaps = check.interview_report([Q])
    assert len(lines) == 2 + 6
    assert "sd: sd-cache(1) < 3" in gaps and "sd: 1 cards < 40" in gaps


def test_cli_is_report_only_unless_strict(capsys):
    from study_pipeline import cli
    assert cli.main(["interview-coverage"]) == 0
    assert cli.main(["interview-coverage", "--strict"]) == 1  # no scopeRefs cards yet
    assert "gaps" in capsys.readouterr().out
