"""P1: turn a raw transcript (RAW_DIR/yt/<lectureId>.json) into a cue-ID evidence pack.

The pack is the only thing a drafter may cite. Cue IDs are the 1-based cue order (`c0001`), so they
are stable only for one transcript: `transcriptSha256` pins them, and a re-fetched transcript with a
different hash invalidates every ledger built on the old one (check D1).

Output (RAW_DIR/work/<lectureId>/pack/, never committed: it holds the transcript text):
  evidence.json  machine form, input to `lecture-check`
  evidence.txt   the same cues as `[c0412 12:34.5] text` lines, for a drafter (NotebookLM text source / API prompt)
"""

import hashlib
import json
import re
from pathlib import Path

from .. import config
from ..config import LECTURE_ID
from ..segments import SegmentError, segments_for

PACK_VERSION = "lecture-pack@1"
CUE_ID = re.compile(r"c(\d{4,})")


class PackError(ValueError):
    pass


def cue_id(n: int) -> str:
    return f"c{n:04d}"


def cue_index(cid: str) -> int | None:
    """`c0412` -> 412; anything else -> None."""
    m = CUE_ID.fullmatch(cid)
    return int(m.group(1)) if m else None


def _canonical(obj) -> bytes:
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def transcript_sha256(cues: list[dict]) -> str:
    """Hash of the cue list exactly as stored (s, e, t). Independent of file formatting and of segments."""
    return hashlib.sha256(_canonical([[c["s"], c["e"], c["t"]] for c in cues])).hexdigest()


def build(raw: dict, manual: dict | None = None) -> dict:
    """Raw transcript dict -> pack dict. Same input, same output (no clock, no randomness).

    A raw transcript of a chapterless lecture has no segments; its split comes from the manual split
    file (`segments.segments_for`, the same function `ingest scan` uses). Pass `manual` to pin it."""
    lid = raw.get("lectureId", "")
    if not LECTURE_ID.fullmatch(lid):
        raise PackError(f"bad lectureId {lid!r}")
    cues = raw.get("cues") or []
    if not cues:
        raise PackError(f"{lid}: transcript has no cues")
    # The manual split file is the source of truth for chapterless lectures, so it wins over segments a
    # raw transcript recorded before the split was edited (raw files are not re-downloaded on every edit).
    try:
        segs = segments_for(lid, None, raw.get("durationSec"), manual) or raw.get("segments") or []
    except SegmentError as e:
        raise PackError(str(e)) from e
    if not segs:
        # Chapterless lectures need AG to split segments first (CONTRACT §3.1); a claim without a
        # segment cannot be range-checked (D2), so refuse instead of inventing one segment.
        raise PackError(f"{lid}: no segments (no YouTube chapters); add a manual split to pipeline/overrides/segments.yaml (CONTRACT §3.1)")
    segs = sorted(segs, key=lambda s: s["startSec"])
    for a, b in zip(segs, segs[1:]):
        if a["endSec"] > b["startSec"]:
            raise PackError(f"{lid}: segments {a['id']} and {b['id']} overlap")

    out_cues, seg_of = [], {}
    for i, c in enumerate(cues, 1):
        if c["e"] < c["s"]:
            raise PackError(f"{lid}: cue {i} ends before it starts")
        # A cue belongs to the segment its start falls in; a cue before the first chapter or after the
        # last one (outros) gets segment None and can still be cited, but D2 will flag it.
        seg = next((s["id"] for s in segs if s["startSec"] <= c["s"] < s["endSec"]), None)
        out_cues.append({"id": cue_id(i), "s": c["s"], "e": c["e"], "seg": seg, "t": c["t"]})
        if seg:
            seg_of.setdefault(seg, []).append(i)

    return {
        "version": PACK_VERSION,
        "lectureId": lid,
        "videoId": raw.get("videoId"),
        "durationSec": raw.get("durationSec"),
        "track": raw.get("track"),
        "via": raw.get("via"),
        "transcriptSha256": transcript_sha256(cues),
        "segments": [
            {
                "id": s["id"], "title": s.get("title", ""), "startSec": s["startSec"], "endSec": s["endSec"],
                "cueFrom": cue_id(seg_of[s["id"]][0]) if s["id"] in seg_of else None,
                "cueTo": cue_id(seg_of[s["id"]][-1]) if s["id"] in seg_of else None,
            }
            for s in segs
        ],
        # Meta sources (syllabus, deck) get ids m01… in a later PR; D8 drops meta claims until then.
        "meta": [],
        "cues": out_cues,
    }


def _clock(sec: float) -> str:
    m, s = divmod(sec, 60)
    h, m = divmod(int(m), 60)
    return f"{h}:{m:02d}:{s:04.1f}" if h else f"{m:02d}:{s:04.1f}"


def render_txt(pack: dict) -> str:
    track = "/".join(pack.get("track") or ["?"])
    lines = [f"# {pack['lectureId']} | track {track} | sha256 {pack['transcriptSha256']}"]
    by_seg: dict = {}
    for c in pack["cues"]:
        by_seg.setdefault(c["seg"], []).append(c)
    for s in pack["segments"]:
        lines.append(f"## [{s['id']}] {s['title']} ({_clock(s['startSec'])}–{_clock(s['endSec'])})")
        lines += [f"[{c['id']} {_clock(c['s'])}] {c['t']}" for c in by_seg.get(s["id"], [])]
    if by_seg.get(None):
        lines.append("## [no-segment] cues outside every chapter")
        lines += [f"[{c['id']} {_clock(c['s'])}] {c['t']}" for c in by_seg[None]]
    return "\n".join(lines) + "\n"


def work_dir(lecture_id: str, root: Path | None = None) -> Path:
    if not LECTURE_ID.fullmatch(lecture_id):
        raise PackError(f"bad lectureId {lecture_id!r}")
    return (root or config.RAW_DIR) / "work" / lecture_id


def write(pack: dict, root: Path | None = None) -> Path:
    d = work_dir(pack["lectureId"], root) / "pack"
    d.mkdir(parents=True, exist_ok=True)
    (d / "evidence.json").write_text(json.dumps(pack, ensure_ascii=False, indent=1, sort_keys=True) + "\n")
    (d / "evidence.txt").write_text(render_txt(pack))
    return d


def load_raw(lecture_id: str, root: Path | None = None) -> dict:
    if not LECTURE_ID.fullmatch(lecture_id):
        raise PackError(f"bad lectureId {lecture_id!r}")
    p = (root or config.RAW_DIR) / "yt" / f"{lecture_id}.json"
    if not p.exists():
        raise PackError(f"{lecture_id}: no transcript at {p} (run `ingest transcripts --only {lecture_id}`)")
    return json.loads(p.read_text())


def load(lecture_id: str, root: Path | None = None) -> dict:
    """Always rebuilt from the raw transcript: cheap, and a stale evidence.json can never be read by mistake."""
    return build(load_raw(lecture_id, root))
