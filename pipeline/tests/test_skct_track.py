"""SKCT 인지역량 track (CONTRACT §3.6): manifest, topic tree, public self-made source."""

import json

import jsonschema
import yaml

from study_pipeline import check
from study_pipeline.config import CONTENT, SCHEMA

S = json.loads(SCHEMA.read_text())
AREAS = ["skct-verbal", "skct-data", "skct-math", "skct-logic", "skct-series"]


def errors(defn: str, obj: dict) -> list[str]:
    v = jsonschema.Draft202012Validator({**S, "$ref": f"#/$defs/{defn}"})
    return [e.message for e in v.iter_errors(obj)]


def test_track_spec_and_areas():
    m = check.exam_manifests()["skct-2026"]
    assert "examSpec" not in m  # no published pass rule, so no mock-exam examSpec
    assert check.track_spec(m) == {"track": "skct", "rootTopic": "skct", "name": "SKCT 종합역량검사", "choiceCount": 5}
    assert [i["topicId"] for s in m["subjects"] for i in s["items"]] == AREAS
    assert m["verifiedAgainstOriginal"] is False  # SK publishes no official syllabus
    assert check.exam_tracks()["skct"] == "skct"


def test_topic_tree_matches_manifest():
    topics = check.load_topics()
    refs = check.syllabus("skct-2026")
    assert set(refs.values()) == set(AREAS)
    assert all(check.under(topics, t, "skct") for t in refs.values())


def test_public_source_is_a_self_made_original():
    src = {s["id"]: s for s in yaml.safe_load((CONTENT / "sources.yaml").read_text())}["skct-original"]
    assert errors("source", {**src, "checkedAt": str(src["checkedAt"])}) == []
    assert (src["kind"], src["license"], src["reuse"]) == ("original", "CC-BY-4.0", "verbatim")
    assert "실제 기출 아님" in src["attribution"]


def test_skct_cards_stay_in_their_track():
    card = {"id": "skct-math-q99", "topicId": "skct-math", "sourceId": "skct-original", "type": "mcq",
            "difficulty": "basic", "roles": ["skct"], "examStandards": ["skct-2026"], "syllabusRefs": ["1.3.1.1"],
            "choices": ["1", "2", "3", "4", "5"], "answerIndex": 0, "reviewTarget": {"cardId": "skct-math-c01"},
            "status": "draft", "generation": {"by": "codex", "model": "gpt-6-luna", "at": "2026-12-17"}}
    assert errors("question", card) == []
    assert errors("question", {**card, "roles": ["skct", "eip"]})
