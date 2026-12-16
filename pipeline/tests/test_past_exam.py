"""Past-exam cards (CONTRACT §3.5): third-party originals, private overlay only, provenance per card.

Synthetic cards only. No real exam text is used here or anywhere in the public repo.
"""

import json

import jsonschema
import pytest
import yaml

from study_pipeline import check
from study_pipeline.config import PRIVATE_LICENSES, SCHEMA

S = json.loads(SCHEMA.read_text())
GEN = "generation: {by: claude-code, model: t, at: '2026-12-17'}"
PAST = {"round": "2022-1", "number": 3, "origin": "official",
        "refs": [{"name": "site A", "retrievedAt": "2026-12-17", "answerIndex": 1}]}


def errors(defn: str, obj: dict) -> list[str]:
    v = jsonschema.Draft202012Validator({**S, "$ref": f"#/$defs/{defn}"})
    return [e.message for e in v.iter_errors(obj)]


def concept(cid: str) -> str:
    return (f"---\nid: {cid}\ntopicId: eip-w-db-sql-use\nsourceId: eip-original\ntype: concept\ndifficulty: basic\n"
            f"roles: [eip]\nexamStandards: [eip-w-2027]\nsyllabusRefs: ['2.2.1.1']\nstatus: draft\n{GEN}\n"
            "---\n## 문제\n\nQ\n\n## 해설\n\nA\n")


def mcq(cid: str, source: str, past: dict | None, answer: int = 1) -> str:
    front = {"id": cid, "topicId": "eip-w-db-sql-use", "sourceId": source, "type": "mcq", "difficulty": "basic",
             "roles": ["eip"], "examStandards": ["eip-w-2027"], "syllabusRefs": ["2.2.1.1"],
             "choices": ["a", "b", "c", "d"], "answerIndex": answer, "reviewTarget": {"cardId": "eip-db-c901"},
             "status": "draft", "generation": {"by": "claude-code", "model": "t", "at": "2026-12-17"}}
    if past is not None:
        front["pastExam"] = past
    return "---\n" + yaml.safe_dump(front, allow_unicode=True) + "---\n## 문제\n\nQ\n\n## 해설\n\n정답: ②\n\n- ① x\n- ② o\n- ③ x\n- ④ x\n"


def run(tmp_path, public: dict[str, str], private: dict[str, str]) -> list[str]:
    pub, priv = tmp_path / "content", tmp_path / "private"
    for root, cards in ((pub, {"eip-db-c901": concept("eip-db-c901"), **public}), (priv, private)):
        d = root / "questions" / "eip-w-db-sql-use"
        d.mkdir(parents=True, exist_ok=True)
        for cid, text in cards.items():
            (d / f"{cid}.md").write_text(text)
    errs, _ = check.check(content=pub, private=priv)
    return [e for e in errs if "eip-db-c901" not in e]  # the synthetic concept is not under test


def test_past_exam_card_in_overlay_passes(tmp_path):
    assert run(tmp_path, {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", PAST)}) == []


def test_past_exam_card_in_public_content_is_refused(tmp_path):
    errs = run(tmp_path, {"eip-past-q1": mcq("eip-past-q1", "eip-past", PAST)}, {})
    assert "questions/eip-w-db-sql-use/eip-past-q1.md: Third-Party-Private source eip-past must not be used in public content/" in errs


def test_past_exam_needs_provenance(tmp_path):
    errs = run(tmp_path, {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", None)})
    assert errs == ["private:questions/eip-w-db-sql-use/eip-past-q1.md: past-exam source and pastExam go together"]


def test_disputed_answer_needs_resolution(tmp_path):
    past = {**PAST, "refs": [*PAST["refs"], {"name": "book B", "retrievedAt": "2026-12-17", "answerIndex": 2}]}
    errs = run(tmp_path, {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", past)})
    assert any("needs resolution" in e for e in errs)
    assert run(tmp_path / "r", {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", {**past, "resolution": "교차 검수: ② 확정"})}) == []


def test_card_answer_differing_from_every_source_needs_resolution(tmp_path):
    errs = run(tmp_path, {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", PAST, answer=3)})
    assert any("needs resolution" in e for e in errs)


def test_ref_answer_out_of_range(tmp_path):
    past = {**PAST, "refs": [{"name": "A", "retrievedAt": "2026-12-17", "answerIndex": 7}], "resolution": "x"}
    errs = run(tmp_path, {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", past)})
    assert any("out of range" in e for e in errs)


def test_private_licenses():
    assert PRIVATE_LICENSES == ("Self-Owned", "Third-Party-Private")


@pytest.mark.parametrize("bad", [
    {"kind": "past-exam", "license": "CC-BY-4.0"},          # past exams are never openly licensed here
    {"kind": "original", "license": "Third-Party-Private"},  # the license is for past exams only
    {"kind": "past-exam", "license": "Third-Party-Private", "reuse": "summary_link"},
])
def test_source_rules(bad):
    base = {"id": "x", "url": "https://example.com", "kind": "past-exam", "license": "Third-Party-Private",
            "reuse": "verbatim", "attribution": "a", "checkedAt": "2026-12-17"}
    assert errors("source", base) == []
    assert errors("source", {**base, **bad})


def test_past_exam_only_on_exam_track_mcq():
    q = yaml.safe_load(mcq("q", "eip-past", PAST).split("---\n")[1])
    assert errors("question", q) == []
    assert errors("question", {**q, "type": "concept"})
    assert errors("question", {**q, "pastExam": {k: v for k, v in PAST.items() if k != "refs"}})
    interview = {"id": "i", "topicId": "algorithm", "sourceId": "s", "type": "concept", "difficulty": "basic",
                 "roles": ["mle"], "reviewTarget": {"noteId": "n"}, "status": "draft",
                 "generation": {"by": "claude-code", "model": "t", "at": "2026-12-17"}, "pastExam": PAST}
    assert errors("question", interview)


@pytest.mark.parametrize("bad", [[], "x", {"round": "2022-1", "origin": "official", "refs": "A"}])
def test_malformed_past_exam_is_reported_not_crashing(tmp_path, bad):
    errs = run(tmp_path, {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", bad)})
    assert errs and all("eip-past-q1" in e for e in errs)


def test_blank_resolution_does_not_count(tmp_path):
    past = {**PAST, "refs": [*PAST["refs"], {"name": "B", "retrievedAt": "2026-12-17", "answerIndex": 2}], "resolution": " "}
    errs = run(tmp_path, {}, {"eip-past-q1": mcq("eip-past-q1", "eip-past", past)})
    assert any("needs resolution" in e for e in errs)
