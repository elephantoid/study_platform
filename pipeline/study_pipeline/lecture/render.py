"""P6: render the kept claims of a judged ledger into content/lectures/<course>/<lectureId>.md.

Ownership (owner decision 6): AG keeps the lecture shell (id, course, term, video, segment ids and
boundaries, topicIds). The pipeline writes only the generated fields, and only from kept claims:
  segments[].title       YouTube chapter title from pipeline/manifests/videos.json (source metadata)
  segments[].summaryKo   kept `summaryKo` claims of the chapter, in order
  segments[].readingParagraphs
                         kept `notes` claims in lecture time order, grouped into paragraphs (a new one
                         after PARAGRAPH_MAX sentences or a gap of more than PARAGRAPH_GAP_SEC between cited
                         ranges); every sentence carries its cited seconds so the reader can jump to the video.
                         The page reads as a short textbook chapter (owner, 2026-12-02: 10–15 min of reading
                         instead of a one-hour video), not as cards.
  generation             by: pipeline, claimsRef, transcriptSha256, drafter and judge models
syllabus and slideRange are dropped: they are meta the pipeline has no source for (D8), and the
v2 files carried dates the 2026-11-16 review found wrong.

The ledger is committed next to the render (pipeline/manifests/claims/<lectureId>.json) with
`evidenceSec` on every kept claim, so `ingest check` re-renders without the transcript (CI) and any
sentence not in the ledger is an error.
"""

import json
from pathlib import Path

import yaml

from .. import config
from .pack import cue_index

RENDER_ID = "lecture-render@2"
PARAGRAPH_MAX = 4
PARAGRAPH_GAP_SEC = 45
SHELL_KEYS = ("id", "sourceId", "course", "term", "title", "lectureNo", "videoId", "durationSec", "hasCaptions")
BODY = ("## 강의 읽기 자료\n\n"
        "이 문서의 구간 요약과 본문 문장은 자막 근거 검증 파이프라인이 만들었다. 문장마다 자막 구간을 인용했고, "
        "서로 다른 계열의 판정자 두 명이 모두 자막이 뒷받침한다고 본 문장만 남겼다. 각 문장의 시각을 누르면 근거 구간으로 영상이 이동한다.\n")


class RenderError(ValueError):
    pass


def claims_ref(lecture_id: str) -> str:
    return f"pipeline/manifests/claims/{lecture_id}.json"


def with_evidence(ledger: dict, pack: dict) -> dict:
    """Copy of the ledger with evidenceSec (cue seconds) on every kept claim. Needs the transcript once."""
    out = json.loads(json.dumps(ledger))
    if out["transcriptSha256"] != pack["transcriptSha256"]:
        raise RenderError("ledger and pack disagree on the transcript")
    for c in out["claims"]:
        if c["status"] != "kept":
            continue
        ev = []
        for x in c["cites"]:
            if "from" in x:
                i, j = cue_index(x["from"]), cue_index(x["to"])
                ev.append({"fromSec": pack["cues"][i - 1]["s"], "toSec": pack["cues"][j - 1]["e"]})
        c["evidenceSec"] = ev
    return out


def manifest_titles(lecture_id: str, manifest: dict | None = None) -> dict[str, str]:
    if manifest is None:
        p = config.MANIFEST_DIR / "videos.json"
        manifest = json.loads(p.read_text()) if p.exists() else {}
    for e in manifest.values():
        for v in e.get("videos", {}).values():
            if v.get("lectureId") == lecture_id:
                return {s["id"]: s["title"] for s in v.get("segments") or []}
    return {}


def _kept(ledger: dict, seg_id: str, field: str) -> list[dict]:
    cs = [c for c in ledger["claims"]
          if c["status"] == "kept" and c["segmentId"] == seg_id and c["field"].split("/")[2:3] == [field]]
    for c in cs:
        if not c.get("evidenceSec"):
            raise RenderError(f"{c['id']}: kept claim without evidenceSec (render through `ingest lecture-render`)")
    return cs


def _span(c: dict) -> dict:
    ev = c["evidenceSec"]
    return {"fromSec": min(e["fromSec"] for e in ev), "toSec": max(e["toSec"] for e in ev)}


def generated(ledger: dict, shell_segments: list[dict], titles: dict[str, str]) -> list[dict]:
    """Segments with the generated fields filled from kept claims (shell fields copied as they are)."""
    out = []
    for s in shell_segments:
        sid = s["id"]
        title = titles.get(sid)
        if not title:
            raise RenderError(f"{sid}: no chapter title in the manifest")
        seg = {"id": sid, "startSec": s["startSec"], "endSec": s["endSec"], "title": title,
               "summaryKo": " ".join(c["textKo"] for c in sorted(_kept(ledger, sid, "summaryKo"), key=lambda c: c["order"])),
               "topicIds": s["topicIds"]}
        notes = sorted(_kept(ledger, sid, "notes"), key=lambda c: (_span(c)["fromSec"], c["order"]))
        paragraphs: list[list[dict]] = []
        for c in notes:
            sent = {"textKo": c["textKo"], **_span(c)}
            last = paragraphs[-1] if paragraphs else None
            if last and len(last) < PARAGRAPH_MAX and sent["fromSec"] - last[-1]["toSec"] <= PARAGRAPH_GAP_SEC:
                last.append(sent)
            else:
                paragraphs.append([sent])
        if paragraphs:
            seg["readingParagraphs"] = [{"sentences": p} for p in paragraphs]
        out.append(seg)
    return out


def generation(ledger: dict, front: dict) -> dict:
    judges = sorted({f"{j['family']}:{j['model']}" for c in ledger["claims"] for j in c.get("judges") or []})
    d = ledger["draft"]
    jp = sorted({j.get("promptId") for c in ledger["claims"] for j in c.get("judges") or [] if j.get("promptId")})
    return {
        "by": "pipeline",
        "model": f"draft {d.get('family')}:{d.get('model')}; judges {', '.join(judges)}",
        "at": d["at"],
        "sources": [{"kind": "youtube", "url": f"https://www.youtube.com/watch?v={front['videoId']}"}],
        "claimsRef": claims_ref(ledger["lectureId"]),
        "transcriptSha256": ledger["transcriptSha256"],
        "pipeline": " / ".join([ledger["version"], d.get("promptId") or d["via"], *jp, RENDER_ID]),
    }


def render(front: dict, ledger: dict, titles: dict[str, str]) -> dict:
    """New frontmatter. Generated content changed -> status draft and the old review dropped."""
    if ledger["lectureId"] != front.get("id"):
        raise RenderError(f"ledger is for {ledger['lectureId']}, file is {front.get('id')}")
    missing = [k for k in SHELL_KEYS if k not in front and k != "lectureNo"]
    if missing or not front.get("segments"):
        raise RenderError(f"lecture shell incomplete ({missing or 'segments'}); AG creates the shell (decision 6)")
    out = {k: front[k] for k in SHELL_KEYS if k in front}
    segs = generated(ledger, front["segments"], titles)
    gen = generation(ledger, front)
    same = segs == front.get("segments") and gen == front.get("generation")
    out["status"] = front.get("status", "draft") if same else "draft"
    out["generation"] = gen
    if same and front.get("review"):
        out["review"] = front["review"]
    out["segments"] = segs
    return out


def dump(front: dict) -> str:
    fm = yaml.safe_dump(front, allow_unicode=True, sort_keys=False, width=10_000)
    return f"---\n{fm}---\n\n{BODY}"


def shell(lecture_id: str, topic_ids: list[str], sibling: dict, manifest: dict | None = None) -> dict:
    """A lecture shell built only from source metadata, for a lecture AG has not made a file for yet
    (2026-12-10, CS329Z L02+): id/title/video/duration/chapters from the videos manifest, course/term
    from a sibling lecture file of the same source, and the topics given on the command line for every
    chapter. No generated text: render() fills that from kept claims. AG may refine topicIds later."""
    if manifest is None:
        manifest = json.loads((config.MANIFEST_DIR / "videos.json").read_text())
    for src, e in manifest.items():
        for vid, v in e.get("videos", {}).items():
            if v.get("lectureId") != lecture_id:
                continue
            if not v.get("segments"):
                raise RenderError(f"{lecture_id}: no YouTube chapters; the pipeline cannot segment it")
            if sibling.get("sourceId") != src:
                raise RenderError(f"sibling file is from {sibling.get('sourceId')}, not {src}")
            return {"id": lecture_id, "sourceId": src, "course": sibling["course"], "term": sibling["term"],
                    "title": v["title"], "lectureNo": int(lecture_id.rsplit("-l", 1)[1]), "videoId": vid,
                    "durationSec": v["durationSec"], "hasCaptions": bool(v.get("hasCaptions")), "status": "draft",
                    "segments": [{"id": x["id"], "startSec": x["startSec"], "endSec": x["endSec"],
                                  "topicIds": list(topic_ids)} for x in v["segments"]]}
    raise RenderError(f"{lecture_id}: not in the videos manifest")


def ledger_path(lecture_id: str) -> Path:
    return config.ROOT / claims_ref(lecture_id)


def verify(front: dict, root: Path | None = None) -> list[str]:
    """`ingest check` for a pipeline-rendered lecture: the file must equal a re-render of its ledger.

    Runs from committed files only (ledger + manifest), so CI can run it without transcripts. A sentence
    added, edited or kept by hand that is not a kept claim of the ledger shows up as a difference.
    """
    from . import ledger as ledger_mod

    gen = front.get("generation") or {}
    ref = gen.get("claimsRef") or ""
    p = (root or config.ROOT) / ref
    if not ref or not p.is_file():
        return [f"generation.claimsRef {ref!r}: no such ledger"]
    try:
        led = json.loads(p.read_text())
    except json.JSONDecodeError as e:
        return [f"{ref}: not JSON ({e.msg})"]
    if errs := ledger_mod.validate(led):
        return [f"{ref}: {e}" for e in errs[:5]]
    from ..check import copied_span  # the committed ledger must not carry transcript text either (local hook)

    if hit := copied_span(p.read_text(), led["lectureId"]):
        return [f"{ref}: copies 12+ consecutive transcript words: \"{hit}\""]
    if led["transcriptSha256"] != gen.get("transcriptSha256"):
        return [f"{ref}: transcriptSha256 differs from generation.transcriptSha256"]
    try:
        want = render(front, led, manifest_titles(front.get("id", "")))
    except RenderError as e:
        return [f"{ref}: {e}"]
    errors = []
    if want["generation"] != gen:
        errors.append("generation differs from a re-render of the claims ledger")
    have = {s["id"]: s for s in front.get("segments") or []}
    for s in want["segments"]:
        h = have.get(s["id"], {})
        for k in ("title", "summaryKo", "readingParagraphs"):
            if h.get(k) != s.get(k):
                errors.append(f"segment {s['id']}: {k} is not the render of the kept claims in {ref}")
        for p in h.get("readingParagraphs") or []:
            for x in p.get("sentences") or []:
                lo, hi = h.get("startSec", 0) - 30, h.get("endSec", 0) + 30
                if not (lo <= x.get("fromSec", -1) <= x.get("toSec", -1) <= hi):
                    errors.append(f"segment {s['id']}: sentence evidence {x.get('fromSec')}–{x.get('toSec')}s is outside the segment ±30 s")
                    break
        extra = set(h) - set(s)
        if extra:
            errors.append(f"segment {s['id']}: fields the renderer does not write: {sorted(extra)}")
    return errors
