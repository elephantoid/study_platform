"""Finance exam tracks (cim 투자자산운용사, cca 신용분석사): schema and ingest check (CONTRACT §3.4).

Cards here are synthetic. Real finance cards are Self-Owned and live only in the private overlay.
"""

import inspect
import json
import shutil

import jsonschema
import pytest
import yaml

from study_pipeline import check
from study_pipeline.config import CONTENT, SCHEMA

S = json.loads(SCHEMA.read_text())


def errors(defn: str, obj: dict) -> list[str]:
    v = jsonschema.Draft202012Validator({**S, "$ref": f"#/$defs/{defn}"})
    return [e.message for e in v.iter_errors(obj)]


GEN = {"by": "claude-code", "model": "m", "at": "2026-12-02"}
BASIS = [{"kind": "statute", "ref": "자본시장과 금융투자업에 관한 법률 제3조", "url": "https://www.law.go.kr/법령/자본시장과금융투자업에관한법률"}]
CIM = {
    "id": "cim-law-c001", "topicId": "cim-s3-law", "sourceId": "cim-original", "type": "concept",
    "difficulty": "basic", "roles": ["cim"], "examStandards": ["cim-2026"], "syllabusRefs": ["3.2.1.1"],
    "basis": BASIS, "asOf": "2026-12-02", "reviewTarget": {"cardId": "cim-law-c002"}, "status": "draft", "generation": GEN,
}
CIM_MCQ = {**CIM, "id": "cim-law-q001", "type": "mcq", "calc": False, "choices": ["a", "b", "c", "d"], "answerIndex": 0,
           "reviewTarget": {"cardId": "cim-law-c001"}}
CCA_MCQ = {
    "id": "cca-fin-q001", "topicId": "cca-credit-fin", "sourceId": "cca-original", "type": "mcq", "calc": True,
    "difficulty": "basic", "roles": ["cca"], "examStandards": ["cca-2027"], "syllabusRefs": ["3.1.1.1"],
    "choices": ["1", "2", "3", "4", "5"], "answerIndex": 0, "reviewTarget": {"cardId": "cca-fin-c001"},
    "status": "draft", "generation": GEN,
}


def test_finance_cards_accepted():
    assert errors("question", CIM) == []
    assert errors("question", CIM_MCQ) == []
    assert errors("question", CCA_MCQ) == []


def test_finance_mcq_must_say_whether_it_is_a_calculation():
    assert errors("question", {k: v for k, v in CCA_MCQ.items() if k != "calc"})
    assert errors("question", {**CIM_MCQ, "calc": False}) == []


def test_track_specs():
    """cim·cca manifests carry a trackSpec (no mock-exam examSpec): choice count, root topic."""
    for std, track, n in (("cim-2026", "cim", 4), ("cca-2027", "cca", 5)):
        m = check.exam_manifests()[std]
        assert "examSpec" not in m and errors("trackSpec", m["trackSpec"]) == []
        assert check.track_spec(m) == {**m["trackSpec"], "track": track, "rootTopic": track, "choiceCount": n}
    assert errors("trackSpec", {"track": "cim", "rootTopic": "cim", "name": "x", "choiceCount": 4, "minutes": 1})


@pytest.mark.parametrize("bad", [
    {"roles": ["cim", "mle"]},                     # tracks are not mixed with interview roles
    {"roles": ["cim", "cca"]},                     # nor with each other
    {"calc": True},                                # calc is for mcq only (CIM is a concept card)
    {"basis": [{"kind": "law", "ref": "x"}]},      # closed basis kinds
    {"basis": []},
])
def test_finance_rules(bad):
    assert errors("question", {**CIM, **bad})


@pytest.mark.parametrize("field,value", [("basis", BASIS), ("asOf", "2026-12-02"), ("calc", False)])
def test_interview_cards_cannot_carry_finance_fields(field, value):
    card = {"id": "x", "topicId": "algorithm", "sourceId": "boost-ai-tech-interview", "type": "concept",
            "difficulty": "basic", "roles": ["mle"], "reviewTarget": {"noteId": "n"}, "status": "draft", "generation": GEN}
    assert errors("question", card) == []
    assert errors("question", {**card, field: value})


def test_self_owned_sources():
    src = {"id": "own", "url": "https://example.com", "kind": "original", "license": "Self-Owned", "reuse": "verbatim",
           "attribution": "자체 제작 · 실제 기출 아님", "checkedAt": "2026-12-02"}
    assert errors("source", src) == []
    assert errors("source", {**src, "kind": "repo"})  # Self-Owned is only for our own originals
    srcs = {s["id"]: s for s in yaml.safe_load((CONTENT / "sources.yaml").read_text())}
    assert {srcs[i]["license"] for i in ("cim-original", "cca-original")} == {"Self-Owned"}


def test_topic_tree_matches_manifests():
    topics = check.load_topics()
    for std, root in (("cim-2026", "cim"), ("cca-2027", "cca")):
        refs = check.syllabus(std)
        assert refs and all(check.under(topics, t, root) for t in refs.values())
        assert check.volatile_topics(std) <= set(refs.values())
    tracks = check.exam_tracks()
    assert tracks["cim"] == "cim" and tracks["cca"] == "cca"


def _content(tmp_path):
    root = tmp_path / "content"
    root.mkdir()
    for f in ("schema.json", "sources.yaml", "topics.yaml"):
        shutil.copy(CONTENT / f, root / f)
    return root


def _write(root, front: dict):
    p = root / "questions" / front["topicId"] / f"{front['id']}.md"
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text("---\n" + yaml.safe_dump(front, allow_unicode=True) + "---\n## 문제\n\nQ\n\n## 해설\n\nA\n")


# Self-Owned cards belong to the private overlay (#20). Where check() reads one, put them there.
OVERLAY = "private" in inspect.signature(check.check).parameters


def run(monkeypatch, tmp_path, *cards):
    pub = _content(tmp_path)
    root = tmp_path / "private" if OVERLAY else pub
    _write(root, {**CIM, "id": "cim-law-c002", "reviewTarget": {"cardId": "cim-law-c001"}})
    _write(root, _clean({**CCA_MCQ, "id": "cca-fin-c001", "type": "concept", "calc": None, "choices": None,
                         "answerIndex": None, "reviewTarget": {"cardId": "cca-fin-c002"}}))
    for c in cards:
        _write(root, _clean(c))
    (pub / "questions").mkdir(exist_ok=True)
    monkeypatch.setattr(check, "CONTENT", pub)
    return check.check(content=pub, private=root) if OVERLAY else check.check(content=pub)


def _clean(card: dict) -> dict:
    return {k: v for k, v in card.items() if v is not None}


def test_check_accepts_finance_cards(monkeypatch, tmp_path):
    cca_c2 = _clean({**CCA_MCQ, "id": "cca-fin-c002", "type": "concept", "calc": None, "choices": None,
                     "answerIndex": None, "reviewTarget": {"cardId": "cca-fin-c001"}})
    errs, warns = run(monkeypatch, tmp_path, CIM, CIM_MCQ, CCA_MCQ, cca_c2)
    # coverage gaps (a started subject needs every 세세항목) are expected warnings for a synthetic sample
    assert errs == [] and [w for w in warns if "card missing" not in w] == [], (errs, warns)


@pytest.mark.parametrize("card,expect", [
    ({**CIM_MCQ, "basis": None}, "is amended over time; needs basis"),
    ({**CIM_MCQ, "asOf": None}, "needs asOf"),
    ({**CIM_MCQ, "topicId": "cca-credit-fin"}, "role cim and a topic under cim go together"),
    ({**CIM_MCQ, "syllabusRefs": ["3.2.9.1"]}, "syllabusRef 3.2.9.1 not in cim-2026"),
    ({**CIM_MCQ, "choices": ["a", "b", "c", "d", "e"]}, "cim-2026 mcq needs exactly 4 choices"),
    ({**CCA_MCQ, "choices": ["1", "2", "3", "4"]}, "cca-2027 mcq needs exactly 5 choices"),
])
def test_check_rejects(monkeypatch, tmp_path, card, expect):
    errs, _ = run(monkeypatch, tmp_path, CIM, _clean(card))
    assert any(expect in e for e in errs), errs


def test_non_volatile_topic_needs_no_basis(monkeypatch, tmp_path):
    bond = _clean({**CIM_MCQ, "id": "cim-bond-q001", "topicId": "cim-s3-bond", "syllabusRefs": ["3.5.1.1"],
                   "basis": None, "asOf": None})
    errs, _ = run(monkeypatch, tmp_path, CIM, bond)
    assert not any("cim-bond-q001" in e for e in errs), errs


def test_finance_cards_cite_their_own_self_owned_source():
    # With a public source a finance card could sit in public content/ (Self-Owned rule only binds the source).
    assert errors("question", {**CIM, "sourceId": "eip-original"})
    assert errors("question", {**CCA_MCQ, "sourceId": "cim-original"})


def test_calc_is_for_mcq_only_even_when_false():
    assert errors("question", {**CIM, "calc": False})
