"""Render (PR 4): kept claims -> lecture file, and the `ingest check` guard that the file equals the render."""

import copy
import json

import jsonschema
import pytest

from study_pipeline import config
from study_pipeline.check import split_front
from study_pipeline.lecture import ledger, render

LID = "fake-2026au-l01"
S1, S2 = f"{LID}-s01", f"{LID}-s02"


def claim(n, seg, field, text, status="kept", sec=(10.0, 20.0)):
    c = {"id": f"{seg}-k{n:03d}", "segmentId": seg, "field": field, "order": n, "textKo": text, "kind": "lecture",
         "cites": [{"from": "c0002", "to": "c0003"}], "status": status}
    if status == "kept":
        c["judges"] = [{"family": "google", "model": "gemini-4-carbon", "verdict": "supported", "promptId": "lecture-judge@2"},
                       {"family": "openai", "model": "gpt-6.2-sol", "verdict": "supported", "promptId": "lecture-judge@2"}]
        c["evidenceSec"] = [{"fromSec": sec[0], "toSec": sec[1]}]
    else:
        c["dropReasons"] = ["judge-partial"]
    return c


@pytest.fixture
def led():
    # 7 notes at 53..59 s (contiguous) and one far away at 200 s
    notes = [claim(i, S1, f"segments/s01/notes/{i}", f"요점 {i}.", sec=(60 - i, 61 - i)) for i in range(1, 8)]
    notes.append(claim(8, S1, "segments/s01/notes/8", "멀리 떨어진 요점.", sec=(200.0, 210.0)))
    return {"version": ledger.VERSION, "lectureId": LID, "transcriptSha256": "a" * 64,
            "draft": {"by": "ai-harness", "family": "anthropic", "model": "claude-sonnet-5-5", "via": "api", "at": "2026-12-02",
                      "promptId": "lecture-draft@1"},
            "claims": [claim(0, S1, "segments/s01/summaryKo/0", "요약 하나."), claim(9, S1, "segments/s01/summaryKo/1", "요약 둘."),
                       claim(10, S1, "segments/s01/notes/9", "버린 문장", status="dropped"), *notes]}


@pytest.fixture
def shell():
    return {"id": LID, "sourceId": "fake-2026au", "course": "cs329z", "term": "Autumn 2026", "title": "Fake", "lectureNo": 1,
            "videoId": "AAAAAAAAAAA", "durationSec": 300, "hasCaptions": True, "status": "reviewed",
            "review": {"by": "human", "verdict": "pass", "at": "2026-12-01"},
            "generation": {"by": "notebooklm", "model": "notebooklm", "at": "2026-11-16",
                           "sources": [{"kind": "youtube", "url": "https://www.youtube.com/watch?v=AAAAAAAAAAA"}]},
            "syllabus": {"lectureNo": 1, "date": "2026-11-09", "instructor": "x", "syllabusUrl": "https://x.edu/"},
            "segments": [{"id": S1, "startSec": 0, "endSec": 240, "title": "생성된 제목", "summaryKo": "옛 요약", "topicIds": ["ai-agents"],
                          "slideRange": "Slides 1–3"},
                         {"id": S2, "startSec": 240, "endSec": 300, "title": "x", "summaryKo": "y", "topicIds": ["ai-agents"]}]}


TITLES = {S1: "Logistics", S2: "Attention"}


def test_render_uses_only_kept_claims(led, shell):
    out = render.render(shell, led, TITLES)
    s1, s2 = out["segments"]
    assert s1["title"] == "Logistics" and s1["summaryKo"] == "요약 하나. 요약 둘."
    assert "slideRange" not in s1 and "syllabus" not in out  # unsourced meta is not rendered
    assert s1["topicIds"] == ["ai-agents"]  # AG shell kept
    paras = [[x["textKo"] for x in p["sentences"]] for p in s1["readingParagraphs"]]
    # time order (7 has the earliest evidence), at most 4 per paragraph, a long gap starts a new one
    assert paras == [["요점 7.", "요점 6.", "요점 5.", "요점 4."], ["요점 3.", "요점 2.", "요점 1."], ["멀리 떨어진 요점."]]
    assert s1["readingParagraphs"][0]["sentences"][0] == {"textKo": "요점 7.", "fromSec": 53, "toSec": 54}
    assert all("버린 문장" not in t for p in paras for t in p)
    assert "slideUnits" not in s1 and s2["summaryKo"] == "" and "readingParagraphs" not in s2
    assert out["status"] == "draft" and "review" not in out  # new text: the old review no longer applies
    assert out["generation"]["claimsRef"] == f"pipeline/manifests/claims/{LID}.json"


def test_rendered_lecture_validates_against_the_contract(led, shell):
    out = json.loads(json.dumps(render.render(shell, led, TITLES)))
    schema = json.loads(config.SCHEMA.read_text())
    v = jsonschema.Draft202012Validator({**schema, "$ref": "#/$defs/lecture"})
    assert [e.message for e in v.iter_errors(out)] == []
    bad = copy.deepcopy(out)
    del bad["generation"]["claimsRef"]
    assert any("claimsRef" in e.message for e in v.iter_errors(bad))
    hand = copy.deepcopy(out)
    hand["generation"] = {"by": "antigravity", "model": "x", "at": "2026-12-02"}  # reading text only from the pipeline
    assert list(v.iter_errors(hand))
    long = copy.deepcopy(out)
    long["segments"][0]["readingParagraphs"][0]["sentences"][0]["textKo"] = "가" * 301
    assert list(v.iter_errors(long))
    rv = copy.deepcopy(out)
    rv["review"] = {"by": "claude-code", "verdict": "pass", "at": "2026-12-02"}
    assert list(v.iter_errors(rv))  # pipeline output: human review only


def test_rerender_of_unchanged_content_keeps_status_and_review(led, shell):
    first = render.render(shell, led, TITLES)
    first["status"], first["review"] = "reviewed", {"by": "human", "verdict": "pass", "at": "2026-12-02"}
    again = render.render(first, led, TITLES)
    assert again["status"] == "reviewed" and again["review"]["by"] == "human"


@pytest.fixture
def repo(tmp_path, monkeypatch, led):
    monkeypatch.setattr(config, "ROOT", tmp_path)
    monkeypatch.setattr(config, "MANIFEST_DIR", tmp_path / "pipeline" / "manifests")
    (tmp_path / "pipeline" / "manifests" / "claims").mkdir(parents=True)
    (tmp_path / "pipeline" / "manifests" / "videos.json").write_text(json.dumps(
        {"fake-2026au": {"videos": {"AAAAAAAAAAA": {"lectureId": LID, "segments": [
            {"id": S1, "title": "Logistics"}, {"id": S2, "title": "Attention"}]}}}}))
    (tmp_path / render.claims_ref(LID)).write_text(ledger.dump(led))
    return tmp_path


def test_verify_accepts_the_render_and_rejects_hand_edits(repo, led, shell):
    f = split_front(render.dump(render.render(shell, led, render.manifest_titles(LID))))[0]
    assert render.verify(f) == []
    added = copy.deepcopy(f)
    added["segments"][0]["readingParagraphs"][0]["sentences"].append({"textKo": "손으로 넣은 문장.", "fromSec": 1, "toSec": 2})
    assert any("readingParagraphs is not the render" in e for e in render.verify(added))
    edited = copy.deepcopy(f)
    edited["segments"][0]["summaryKo"] = "요약 하나. 바꾼 요약."
    assert any("summaryKo" in e for e in render.verify(edited))
    extra = copy.deepcopy(f)
    extra["segments"][0]["slideRange"] = "Slides 1–3"
    assert any("does not write" in e for e in render.verify(extra))
    moved = copy.deepcopy(f)
    moved["segments"][0]["readingParagraphs"][0]["sentences"][0]["fromSec"] = 500
    assert any("outside the segment" in e for e in render.verify(moved))
    nolink = copy.deepcopy(f)
    nolink["generation"]["claimsRef"] = "pipeline/manifests/claims/other-2026au-l01.json"
    assert any("no such ledger" in e for e in render.verify(nolink))


def test_verify_rejects_a_ledger_that_breaks_the_judge_rule(repo, led, shell):
    f = split_front(render.dump(render.render(shell, led, render.manifest_titles(LID))))[0]
    bad = copy.deepcopy(led)
    bad["claims"][0]["judges"][1]["family"] = "google"  # two judges, one family
    (repo / render.claims_ref(LID)).write_text(ledger.dump(bad))
    assert any("two different model families" in e for e in render.verify(f))


def test_render_refuses_kept_claims_without_evidence(led, shell):
    del led["claims"][0]["evidenceSec"]
    with pytest.raises(render.RenderError, match="evidenceSec"):
        render.render(shell, led, TITLES)


def test_shell_from_manifest_has_no_generated_text():
    from study_pipeline.lecture import render as r
    man = {"src-2026au": {"videos": {"VID": {"lectureId": "src-2026au-l02", "title": "T", "durationSec": 100,
                                              "hasCaptions": True, "segments": [
                                                  {"id": "src-2026au-l02-s01", "startSec": 0, "endSec": 60, "title": "a"},
                                                  {"id": "src-2026au-l02-s02", "startSec": 60, "endSec": 100, "title": "b"}]}}}}
    sib = {"sourceId": "src-2026au", "course": "src", "term": "Autumn 2026"}
    sh = r.shell("src-2026au-l02", ["ai-agents"], sib, man)
    assert sh["lectureNo"] == 2 and sh["videoId"] == "VID" and sh["status"] == "draft"
    assert [set(s) for s in sh["segments"]] == [{"id", "startSec", "endSec", "topicIds"}] * 2
    man["src-2026au"]["videos"]["VID"]["segments"] = []
    with pytest.raises(r.RenderError, match="no YouTube chapters"):
        r.shell("src-2026au-l02", ["ai-agents"], sib, man)
