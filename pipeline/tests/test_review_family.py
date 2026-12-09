"""Cross-family review (CONTRACT §3): the reviewer must come from a different model family than the generator.

Tools are not families: antigravity serves Gemini and Claude, so `ingest check` compares the model names,
and the schema adds `codex` (OpenAI) as its own generator/reviewer so a Codex-written card can be reviewed
by Claude Code without pretending to be a human review.
"""

import pytest

from study_pipeline import check
from test_schema import Q, errors

GEN_CODEX = {"by": "codex", "model": "gpt-6.2-sol", "at": "2026-12-10"}
DELEGATED = ["주인 위임 2026-12-10: 기계 교차 검수 통과를 주인 승인으로 갈음, 사람이 본문을 읽지 않음"]


def card(gen, rev=None, status="reviewed"):
    c = {**Q, "generation": gen, "status": status}
    if rev:
        c["review"] = {"verdict": "pass", "at": "2026-12-10", "reasons": DELEGATED, **rev}
    return c


def test_codex_card_reviewed_by_claude_code_passes_schema_and_family_check():
    c = card(GEN_CODEX, {"by": "claude-code", "model": "claude-opus-5-5"})
    assert errors("question", c) == []
    assert check.review_family_errors(c) == []


def test_codex_cannot_review_codex():
    assert errors("question", card(GEN_CODEX, {"by": "codex", "model": "gpt-6.2-sol"}))


@pytest.mark.parametrize("gen, rev", [
    # Different tools, same family: agy's Claude reviewed by Claude Code.
    ({"by": "antigravity", "model": "claude-sonnet-5-5"}, {"by": "claude-code", "model": "claude-opus-5-5"}),
    # Codex labelled as claude-code (the old convention) reviewed by Codex under another tool.
    ({"by": "claude-code", "model": "gpt-6.2-sol"}, {"by": "antigravity", "model": "gpt-6-luna"}),
    ({"by": "claude-code", "model": "gemini-4-carbon"}, {"by": "antigravity", "model": "gemini-4-neon"}),
])
def test_same_family_review_is_rejected(gen, rev):
    c = card({**gen, "at": "2026-12-10"}, rev)
    assert errors("question", c) == []  # the tool pair alone looks fine
    assert any("same family" in e for e in check.review_family_errors(c))


def test_codex_must_name_an_openai_model():
    c = card({**GEN_CODEX, "model": "claude-sonnet-5-5"}, {"by": "claude-code", "model": "claude-opus-5-5"})
    assert any("OpenAI" in e for e in check.review_family_errors(c))


def test_unknown_models_are_not_guessed():
    c = card({"by": "human", "model": "human", "at": "2026-12-10"}, {"by": "claude-code", "model": "claude-opus-5-5"})
    assert check.review_family_errors(c) == []


@pytest.mark.parametrize("idx, ok", [(2, True), (1, False)])
def test_mcq_explanation_must_match_answer_index(idx, ok):
    front = {"type": "mcq", "answerIndex": idx}
    body = "## 문제\n\nq\n\n## 해설\n\n정답: ③\n\n- ③ 정답."
    assert (check.mcq_answer_error(front, body) is None) == ok
