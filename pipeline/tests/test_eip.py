"""Exam track (eip, 정보처리기사 필기) contract: schema S1~S6 and ingest check rules (docs/EIP_RESEARCH.md §4.6)."""

import json
import shutil

import jsonschema
import pytest
import yaml

from study_pipeline import check
from study_pipeline.config import CONTENT, MANIFEST_DIR, SCHEMA

S = json.loads(SCHEMA.read_text())


def errors(defn: str, obj: dict) -> list[str]:
    v = jsonschema.Draft202012Validator({**S, "$ref": f"#/$defs/{defn}"})
    return [e.message for e in v.iter_errors(obj)]


GEN = {"by": "claude-code", "model": "m", "at": "2026-12-02"}
CONCEPT = {
    "id": "eip-db-c001", "topicId": "eip-w-db-sql-use", "sourceId": "eip-original", "type": "concept",
    "difficulty": "basic", "roles": ["eip"], "examStandards": ["eip-w-2027"], "syllabusRefs": ["2.2.2.4"],
    "reviewTarget": {"cardId": "eip-db-c002"}, "status": "draft", "generation": GEN,
}
MCQ = {
    **CONCEPT, "id": "eip-db-q001", "type": "mcq", "choices": ["a", "b", "c", "d"], "answerIndex": 2,
    "reviewTarget": {"cardId": "eip-db-c001"},
}


def test_eip_cards_accepted():
    assert errors("question", CONCEPT) == []
    assert errors("question", MCQ) == []


@pytest.mark.parametrize("drop", ["examStandards", "syllabusRefs"])
def test_eip_needs_exam_standard_tags(drop):
    assert errors("question", {k: v for k, v in MCQ.items() if k != drop})


@pytest.mark.parametrize("bad", [
    {"roles": ["eip", "mle"]},                       # not mixed with interview roles
    {"type": "open", "rubric": {}},                   # concept or mcq only
    {"reviewTarget": {"noteId": "n1"}},               # a wrong answer goes to a concept card
    {"syllabusRefs": ["2.2.2"]},                      # 세세항목 depth
    {"examStandards": ["eip-w-2026"]},                # closed list
])
def test_eip_rules(bad):
    assert errors("question", {**MCQ, **bad})


def test_concept_review_target_is_optional_but_mcq_needs_a_concept_card():
    # 주인 결정 2026-12-02 (AG 추천): 시험 트랙 reviewTarget.cardId 는 mcq 만 필수
    concept = {k: v for k, v in CONCEPT.items() if k != "reviewTarget"}
    assert errors("question", concept) == []
    assert errors("question", {k: v for k, v in MCQ.items() if k != "reviewTarget"}) != []
    assert errors("question", {**MCQ, "reviewTarget": {"noteId": "n1"}}) != []
    interview = {"id": "q1", "topicId": "t", "sourceId": "s", "type": "concept", "difficulty": "basic",
                 "roles": ["mle"], "status": "draft", "generation": GEN}
    assert errors("question", interview) != []  # 면접 카드는 여전히 reviewTarget 필수


def test_exam_spec_schema():
    spec = json.loads((MANIFEST_DIR / "exams" / "eip-w-2027.json").read_text())["examSpec"]
    assert errors("examSpec", spec) == []
    assert spec["choiceCount"] == 4 and spec["questionsPerSubject"] == 20 and spec["minutes"] == 120
    assert errors("examSpec", {**spec, "track": "nope"})
    assert errors("examSpec", {k: v for k, v in spec.items() if k != "choiceCount"})


def test_eip_has_no_follow_ups():
    fu = {"promptMd": "p", "hintKo": "h", "rubricKeywords": ["k"], "modelAnswerKo": "a", "maxScore": 5}
    fus = [{**fu, "id": f"eip-db-q001-f{i}", "order": i} for i in (1, 2, 3)]
    assert errors("question", {**MCQ, "followUps": fus})


def test_interview_cards_cannot_carry_exam_tags():
    q = {"id": "q1", "topicId": "t", "sourceId": "s", "type": "concept", "difficulty": "basic", "roles": ["mle"],
         "reviewTarget": {"noteId": "n1"}, "status": "draft", "generation": GEN}
    assert errors("question", q) == []
    assert errors("question", {**q, "examStandards": ["eip-w-2027"]})


ORIGINAL = {"id": "x", "url": "https://example.org", "kind": "original", "license": "CC-BY-4.0",
            "reuse": "verbatim", "attribution": "자체 제작 · 실제 기출 아님", "checkedAt": "2026-12-02"}


def test_original_source():
    assert errors("source", ORIGINAL) == []
    assert errors("source", {**ORIGINAL, "attribution": "자체 제작"})        # badge must say it is not a real exam item
    assert errors("source", {**ORIGINAL, "reuse": "summary_link"})
    assert errors("source", {**ORIGINAL, "license": "NONE", "reuse": "link_only"})


def test_syllabus_manifest_shape():
    refs = check.syllabus("eip-w-2027")
    assert len(refs) == 174
    topics = check.load_topics()
    assert set(refs.values()) == {t for t in topics if check.under(topics, t, "eip-written") and t.count("-") >= 3}
    assert all(check.under(topics, t, "eip-written") for t in refs.values())


def _content(tmp_path):
    root = tmp_path / "content"
    root.mkdir()
    for f in ("schema.json", "sources.yaml", "topics.yaml"):
        shutil.copy(CONTENT / f, root / f)
    (root / "questions" / "eip-w-db-sql-use").mkdir(parents=True)
    return root


def _write(root, front: dict, body: str):
    p = root / "questions" / front["topicId"] / f"{front['id']}.md"
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text("---\n" + yaml.safe_dump(front, allow_unicode=True) + "---\n" + body)


BODY = "## 문제\n\nQ\n\n## 해설\n\nA\n"


def run(monkeypatch, root):
    monkeypatch.setattr(check, "CONTENT", root)  # load_topics reads <CONTENT>/topics.yaml
    return check.check(content=root)


def test_check_accepts_linked_cards(monkeypatch, tmp_path):
    root = _content(tmp_path)
    _write(root, {**CONCEPT, "reviewTarget": {"cardId": "eip-db-c002"}}, BODY)
    _write(root, {**CONCEPT, "id": "eip-db-c002", "reviewTarget": {"cardId": "eip-db-c001"}}, BODY)
    _write(root, MCQ, BODY)
    errs, warns = run(monkeypatch, root)
    assert errs == [] and [w for w in warns if "card missing" not in w] == []


@pytest.mark.parametrize("front,body,expect", [
    ({**MCQ, "reviewTarget": {"cardId": "nope"}}, BODY, "cardId nope not found"),
    ({**MCQ, "reviewTarget": {"cardId": "eip-db-q002"}}, BODY, "must be another concept card"),
    (MCQ, "## 문제\n\nQ\n", "mcq question needs a '## 해설'"),
    ({**MCQ, "syllabusRefs": ["2.2.2.9"]}, BODY, "syllabusRef 2.2.2.9 not in eip-w-2027"),
    ({**MCQ, "topicId": "algorithm"}, BODY, "role eip and a topic under eip-written go together"),
    ({**MCQ, "choices": ["a", "b", "c"]}, BODY, "eip-w-2027 mcq needs exactly 4 choices"),
])
def test_check_rejects(monkeypatch, tmp_path, front, body, expect):
    root = _content(tmp_path)
    _write(root, {**CONCEPT, "reviewTarget": {"cardId": "eip-db-c001"}, "id": "eip-db-c009"}, BODY)
    _write(root, {**CONCEPT, "reviewTarget": {"cardId": "eip-db-c009"}}, BODY)
    _write(root, {**MCQ, "id": "eip-db-q002"}, BODY)
    _write(root, front, body)
    errs, _ = run(monkeypatch, root)
    assert any(expect in e for e in errs), errs


def test_exposed_card_may_not_target_a_hidden_concept(monkeypatch, tmp_path):
    hidden = {"reason": "r", "decidedBy": "human", "date": "2026-12-02"}
    root = _content(tmp_path)
    _write(root, {**CONCEPT, "reviewTarget": {"cardId": "eip-db-c002"}, "hidden": hidden}, BODY)
    _write(root, {**CONCEPT, "id": "eip-db-c002", "reviewTarget": {"cardId": "eip-db-c001"}, "hidden": hidden}, BODY)
    _write(root, MCQ, BODY)
    errs, _ = run(monkeypatch, root)
    assert [e for e in errs if "reviewTarget" in e] == ["questions/eip-w-db-sql-use/eip-db-q001.md: reviewTarget.cardId eip-db-c001 is hidden"], errs


def test_check_warns_on_ref_outside_topic(monkeypatch, tmp_path):
    root = _content(tmp_path)
    _write(root, {**CONCEPT, "reviewTarget": {"cardId": "eip-db-c002"}}, BODY)
    _write(root, {**CONCEPT, "id": "eip-db-c002", "reviewTarget": {"cardId": "eip-db-c001"}, "syllabusRefs": ["2.4.3.4"]}, BODY)
    errs, warns = run(monkeypatch, root)
    assert errs == [] and any("belongs to eip-w-db-physical" in w for w in warns)


def test_manifest_is_names_only():
    t = json.loads((MANIFEST_DIR / "exams" / "eip-w-2027.json").read_text())
    assert t["verifiedAgainstOriginal"] is True  # Sentinel 이 Q-Net 원문(mcrtrNo=1453)과 대조 (2026-12-31)
    assert t["basis"]["mcrtrNo"] == "1453"


def test_started_subject_must_cover_every_item():
    fronts = [{**MCQ, "syllabusRefs": ["2.2.2.4"]}, {**CONCEPT, "syllabusRefs": ["2.2.2.4"]}]
    gaps = check.coverage_gaps("eip-w-2027", fronts)
    assert len(gaps) == 54  # the other 54 세세항목 of 2과목; subjects 1·3·4 are not started
    assert all(" 2." in g for g in gaps)
    assert "eip-w-2027 2.2.2.4" not in " ".join(gaps)


def test_db_subject_is_fully_covered():
    fronts = [check.split_front(p.read_text())[0] for p in (CONTENT / "questions").rglob("eip-*.md")]
    cov = check.coverage("eip-w-2027", fronts)
    db = {r: n for r, n in cov.items() if r.startswith("2.")}
    assert len(db) == 55
    assert all(n["concept"] >= 1 and n["mcq"] >= 1 for n in db.values()), [r for r, n in db.items() if not (n["concept"] and n["mcq"])]
    assert check.coverage_gaps("eip-w-2027", fronts) == []


def test_eip_coverage_cli_reads_the_exams_manifest(capsys):
    from study_pipeline import cli

    assert cli.main(["eip-coverage"]) == 0
    out = capsys.readouterr().out
    assert "2과목 데이터베이스 구축: 세세항목 55/55 완료" in out
    assert out.count("과목 ") == 4
