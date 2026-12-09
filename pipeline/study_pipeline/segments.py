"""Lecture segments: YouTube chapters, or manual splits for chapterless lectures (CONTRACT §3.1).

A segment is `{id, title, startSec, endSec}` with id `<lectureId>-s<NN>`. Lectures with YouTube
chapters use them as segments. Chapterless lectures get their split from `pipeline/overrides/segments.yaml`
(AG splits, a reviewer checks it against the transcript), so a re-scan of the playlist or a re-download
of the transcript keeps it. `ingest scan`, `ingest transcripts` and `lecture-pack` all go through
`segments_for`, so the manifest, the raw transcript and the evidence pack agree on the same ids.

File format, one entry per lecture, starts ascending (each segment ends where the next one starts,
the last one at the video's duration):

    cs329z-2026au-l04:
      - { startSec: 0, title: "Introduction" }
      - { startSec: 412, title: "Toolformer" }
"""

import re
from pathlib import Path

import yaml

from .config import LECTURE_ID, OVERRIDES_DIR

MANUAL = OVERRIDES_DIR / "segments.yaml"
# One line, no control characters: titles land in markdown headings of LLM inputs (transcript md, evidence pack).
TITLE = re.compile(r"[^\x00-\x1f\x7f]{1,200}")


class SegmentError(ValueError):
    pass


def with_segment_ids(lecture_id: str, chapters: list[dict], duration: int | None) -> list[dict]:
    out = []
    for i, c in enumerate(chapters):
        end = chapters[i + 1]["startSec"] if i + 1 < len(chapters) else (duration or c["startSec"])
        out.append({"id": f"{lecture_id}-s{i + 1:02d}", "title": c["title"], "startSec": c["startSec"], "endSec": end})
    return out


def load_manual(path: Path = MANUAL) -> dict[str, list[dict]]:
    """Read and validate the manual split file. A missing file means no manual splits."""
    if not path.exists():
        return {}
    data = yaml.safe_load(path.read_text()) or {}
    if not isinstance(data, dict):
        raise SegmentError(f"{path.name}: top level must be a mapping lectureId -> segments")
    for lid, segs in data.items():
        if not isinstance(lid, str) or not LECTURE_ID.fullmatch(lid):
            raise SegmentError(f"{path.name}: bad lectureId {lid!r}")
        if not isinstance(segs, list) or not segs:
            raise SegmentError(f"{path.name}: {lid}: needs a non-empty list of segments")
        prev = -1
        for i, s in enumerate(segs, 1):
            if not isinstance(s, dict) or set(s) != {"startSec", "title"}:
                raise SegmentError(f"{path.name}: {lid} s{i:02d}: keys must be exactly startSec, title")
            start, title = s["startSec"], s["title"]
            if not isinstance(start, int) or isinstance(start, bool) or start < 0:
                raise SegmentError(f"{path.name}: {lid} s{i:02d}: startSec must be a non-negative integer")
            if not isinstance(title, str) or not TITLE.fullmatch(title) or title.splitlines() != [title] or not title.strip():
                raise SegmentError(f"{path.name}: {lid} s{i:02d}: title must be 1-200 chars on one line")
            if start <= prev:
                raise SegmentError(f"{path.name}: {lid} s{i:02d}: startSec must increase")
            prev = start
    return data


def segments_for(lecture_id: str, chapters: list[dict] | None, duration: int | None, manual: dict | None = None) -> list[dict]:
    """YouTube chapters win; otherwise the manual split; otherwise no segments (AG must split first)."""
    if chapters:
        return with_segment_ids(lecture_id, chapters, duration)
    split = (load_manual() if manual is None else manual).get(lecture_id)
    if not split:
        return []
    if not duration:
        raise SegmentError(f"{lecture_id}: manual split needs the video duration")
    if split[-1]["startSec"] >= duration:
        raise SegmentError(f"{lecture_id}: last manual segment starts at {split[-1]['startSec']}s, not before the end ({duration}s)")
    return with_segment_ids(lecture_id, split, duration)


__all__ = ["MANUAL", "SegmentError", "load_manual", "segments_for", "with_segment_ids"]
