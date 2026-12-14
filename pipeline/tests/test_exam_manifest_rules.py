"""`ingest check` reads exams/*.json with the server loader's rules (fail closed, CONTRACT §3.2).

The server (loader.rs load_exams) refuses to boot on these files, so the checker must report them
instead of skipping them.
"""

import json
import shutil

import pytest

from study_pipeline import check
from study_pipeline.config import MANIFEST_DIR

EIP = json.loads((MANIFEST_DIR / "exams" / "eip-w-2027.json").read_text())


@pytest.fixture
def exams(tmp_path, monkeypatch):
    d = tmp_path / "exams"
    shutil.copytree(MANIFEST_DIR / "exams", d)
    monkeypatch.setattr(check, "MANIFEST_DIR", tmp_path)
    check._exam_files.cache_clear()
    check.exam_manifests.cache_clear()
    yield d
    check._exam_files.cache_clear()
    check.exam_manifests.cache_clear()


def problems() -> list[str]:
    check._exam_files.cache_clear()
    check.exam_manifests.cache_clear()
    return list(check._exam_files()[1])


def test_real_manifests_have_no_problems(exams):
    assert problems() == []


@pytest.mark.parametrize("name, text, expect", [
    ("x-2030.json", "{not json", "invalid JSON"),
    ("x-2030.json", json.dumps({"standard": "x-2030"}), "needs a string `standard` and `subjects`"),
    ("y-2030.json", json.dumps({**EIP, "standard": "x-2030"}), "file name must be"),
    ("x-2030.json", json.dumps({"standard": "x-2030", "subjects": []}), "exactly one of examSpec and trackSpec"),
    ("x-2030.json", json.dumps({**EIP, "standard": "x-2030", "examSpec": None}), "examSpec"),
])
def test_bad_manifest_is_reported_not_skipped(exams, name, text, expect):
    (exams / name).write_text(text)
    assert any(expect in p for p in problems())


def test_subject_numbers_must_be_integers(exams):
    bad = json.loads(json.dumps(EIP))
    bad["standard"] = "x-2030"
    bad["examSpec"]["rootTopic"] = EIP["examSpec"]["rootTopic"]
    bad["subjects"][0]["items"][0]["no"] = "1"
    (exams / "x-2030.json").write_text(json.dumps(bad))
    assert any("integer `no`" in p for p in problems())
    assert "x-2030" not in check.exam_manifests()


def test_one_track_one_root_topic(exams):
    other = {**EIP, "standard": "x-2030", "examSpec": {**EIP["examSpec"], "rootTopic": "eip-w-swdev"}}
    (exams / "x-2030.json").write_text(json.dumps(other))
    assert any("more than one rootTopic" in p for p in problems())
