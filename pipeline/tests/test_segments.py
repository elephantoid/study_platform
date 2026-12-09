"""Manual segments for chapterless lectures (CONTRACT §3.1): one function feeds scan, transcripts and pack."""

import copy
import json
from pathlib import Path
from types import SimpleNamespace

import pytest

from study_pipeline import config, segments, youtube
from study_pipeline.lecture import pack

FIX = Path(__file__).parent / "fixtures" / "lecture"
LID = "fake-2026au-l01"
SPLIT = {LID: [{"startSec": 0, "title": "Logistics"}, {"startSec": 60, "title": "Attention"}]}


def test_chapters_win_over_manual_split():
    chapters = [{"startSec": 0, "title": "Intro"}]
    assert segments.segments_for(LID, chapters, 120, SPLIT) == [{"id": f"{LID}-s01", "title": "Intro", "startSec": 0, "endSec": 120}]


def test_manual_split_when_chapterless():
    assert segments.segments_for(LID, [], 120, SPLIT) == [
        {"id": f"{LID}-s01", "title": "Logistics", "startSec": 0, "endSec": 60},
        {"id": f"{LID}-s02", "title": "Attention", "startSec": 60, "endSec": 120},
    ]
    assert segments.segments_for("fake-2026au-l02", None, 120, SPLIT) == []


def test_manual_split_must_start_before_the_end():
    with pytest.raises(segments.SegmentError, match="before the end"):
        segments.segments_for(LID, [], 60, SPLIT)
    with pytest.raises(segments.SegmentError, match="duration"):
        segments.segments_for(LID, [], None, SPLIT)


@pytest.mark.parametrize("body, msg", [
    ("[1, 2]", "top level"),
    ("Bad-Id:\n  - {startSec: 0, title: a}", "bad lectureId"),
    (f"{LID}: []", "non-empty"),
    (f"{LID}:\n  - {{startSec: 0, title: a, endSec: 5}}", "exactly"),
    (f"{LID}:\n  - {{startSec: -1, title: a}}", "non-negative"),
    (f"{LID}:\n  - {{startSec: 0, title: ' '}}", "title"),
    (f"{LID}:\n  - {{startSec: 0, title: \"a\\nb\"}}", "one line"),
    (f"{LID}:\n  - {{startSec: 0, title: \"a\\u2028b\"}}", "one line"),
    (f"{LID}:\n  - {{startSec: 0, title: \"ab\\u2029\"}}", "one line"),
    (f"{LID}:\n  - {{startSec: 10, title: a}}\n  - {{startSec: 10, title: b}}", "increase"),
])
def test_load_manual_rejects(tmp_path, body, msg):
    p = tmp_path / "segments.yaml"
    p.write_text(body)
    with pytest.raises(segments.SegmentError, match=msg):
        segments.load_manual(p)


def test_load_manual_missing_file(tmp_path):
    assert segments.load_manual(tmp_path / "none.yaml") == {}


def test_pack_uses_manual_split_for_chapterless_raw():
    raw = json.loads((FIX / f"{LID}.json").read_text())
    want = pack.build(copy.deepcopy(raw))
    raw["segments"] = []
    with pytest.raises(pack.PackError, match="no segments"):
        pack.build(copy.deepcopy(raw), manual={})
    with pytest.raises(pack.PackError, match="duration"):
        pack.build({**copy.deepcopy(raw), "durationSec": None}, manual=SPLIT)
    got = pack.build(raw, manual=SPLIT)
    assert got == want
    # An edited split wins over the segments a raw transcript recorded earlier.
    raw["segments"] = want["segments"]
    edited = {LID: [{"startSec": 0, "title": "Logistics"}, {"startSec": 30, "title": "More logistics"}, {"startSec": 60, "title": "Attention"}]}
    assert [s["id"] for s in pack.build(raw, manual=edited)["segments"]] == [f"{LID}-s01", f"{LID}-s02", f"{LID}-s03"]


def test_scan_uses_manual_split(monkeypatch):
    rec = {"videoId": "AAAAAAAAAAA", "title": "Fake lecture 1", "durationSec": 120, "chapterList": []}
    monkeypatch.setattr(youtube, "list_playlist", lambda pid, limit: ["AAAAAAAAAAA"])
    monkeypatch.setattr(youtube, "_video_record", lambda s, v, guard: dict(rec))
    monkeypatch.setattr(youtube, "lecture_ids", lambda sid, avail, titles, assigned: {"AAAAAAAAAAA": LID})
    monkeypatch.setattr(youtube, "load_manual", lambda: SPLIT)
    src = SimpleNamespace(kind="youtube-playlist", id="fake-2026au", playlist_id="PLfake")
    out = youtube.scan([src], {}, guard=None)
    assert [s["id"] for s in out["fake-2026au"]["videos"]["AAAAAAAAAAA"]["segments"]] == [f"{LID}-s01", f"{LID}-s02"]


def test_repo_split_file_matches_manifest():
    manual = segments.load_manual()
    videos = {v["lectureId"]: v for e in json.loads((config.MANIFEST_DIR / "videos.json").read_text()).values()
              for v in e["videos"].values() if v.get("lectureId")}
    for lid, split in manual.items():
        v = videos.get(lid)
        assert v is not None, f"{lid}: not in videos.json"
        assert not v.get("chapterList"), f"{lid}: has YouTube chapters, which win; drop the manual split"
        assert v["segments"] == segments.segments_for(lid, [], v["durationSec"], manual), f"{lid}: re-run `ingest scan`"
