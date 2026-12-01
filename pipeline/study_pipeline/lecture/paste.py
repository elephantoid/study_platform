"""NotebookLM paste input (owner decision 1, optional; design report flow A).

The owner uploads evidence.txt as a NotebookLM text source, asks with the fixed prompt, and saves the
answer to a file. Accepted shapes, mixed freely:

  ## [cme295-2025au-l01-s03] optional title        -> following lines belong to this chapter
  - 강의는 NLP 과제를 세 갈래로 나눈다. [c0412–c0419]
  1. 두 번째 문장이다 [c0420-c0425, c0430]         -> several ranges, en dash / hyphen / tilde, list markers
  {"segmentId": "...", "textKo": "...", "cites": [{"from": "c0412", "to": "c0419"}]}   (JSON Lines)

A sentence with no [c…] citation is kept as a claim with no cites, so `lecture-check` drops it (D1) and
the drop is visible. NotebookLM's own footnote markers ("[1]", "[2, 3]") are removed. Without a chapter
heading, a sentence goes to the chapter of its first cited cue.
"""

import hashlib
import json
import re
from datetime import date

from . import ledger as ledger_mod
from .draft import to_claims
from .pack import cue_index

NOTEBOOKLM_PROMPT = """첨부한 텍스트 소스는 강의 자막이다. 줄마다 [cue-id mm:ss] 가 붙어 있고, ## [구간 ID] 로 챕터가 나뉜다.
챕터마다 아래 형식으로 한국어 학습 문장을 써라.

## [구간 ID]
- 문장 하나. [c0412–c0419]

규칙:
1. 자막에서 강사가 말한 것만 쓴다. 일반 지식, 교과서 설명, 자막에 없는 예시·숫자·논문·이름, "보충" 문장은 쓰지 않는다. 인용할 수 없으면 쓰지 않는다.
2. 모든 문장 끝에 근거 cue 범위를 [c0412–c0419] 형식으로 1~3개 단다. 범위 하나는 90초 이하.
3. 슬라이드 번호, 날짜, 강사 이름, 수업 운영 정보는 자막에서 말한 경우에만 쓴다.
4. 한 줄에 한 문장, 150자 이하, ~다 체. 영어 원문을 8단어 이상 그대로 옮기지 않는다.
5. 챕터당 2~15문장, 강의 순서대로.
"""

_HEAD = re.compile(r"^#+\s*\[([a-z0-9-]+-s\d\d)\]")
_CITE = re.compile(r"\[(\s*c\d{4,}(?:\s*[–—\-~]\s*c\d{4,})?(?:\s*[,;]\s*c\d{4,}(?:\s*[–—\-~]\s*c\d{4,})?)*\s*)\]")
_RANGE = re.compile(r"(c\d{4,})(?:\s*[–—\-~]\s*(c\d{4,}))?")
_FOOTNOTE = re.compile(r"\[\d+(?:\s*[,\-–]\s*\d+)*\]")
_LIST = re.compile(r"^\s*(?:[-*•]|\d+[.)])\s+")


def parse(text: str, pack: dict) -> list[tuple[str | None, dict]]:
    """[(segmentId or None, {textKo, cites})] in reading order."""
    seg_ids = {s["id"] for s in pack["segments"]}
    out, current = [], None
    for raw in text.splitlines():
        line = raw.strip()
        if not line:
            continue
        if m := _HEAD.match(line):
            current = m.group(1) if m.group(1) in seg_ids else None
            continue
        if line.startswith("#"):
            current = None  # a heading without a chapter id ends the previous chapter
            continue
        if line.startswith("{"):
            try:
                d = json.loads(line)
            except json.JSONDecodeError:
                d = None
            if isinstance(d, dict) and isinstance(d.get("textKo"), str):
                cites = [{"from": c["from"], "to": c["to"]} for c in d.get("cites") or []
                         if isinstance(c, dict) and "from" in c and "to" in c]
                out.append((d.get("segmentId") if d.get("segmentId") in seg_ids else current,
                            {"textKo": " ".join(d["textKo"].split()), "cites": cites}))
                continue
        cites = []
        for m in _CITE.finditer(line):
            for a, b in _RANGE.findall(m.group(1)):
                cites.append({"from": a, "to": b or a})
        body = _FOOTNOTE.sub("", _CITE.sub("", _LIST.sub("", line)))
        body = " ".join(body.split()).strip()
        if body:
            out.append((current, {"textKo": body, "cites": cites}))
    return out


def _segment_of(item: dict, pack: dict) -> str | None:
    for c in item["cites"]:
        i = cue_index(c["from"])
        if i and 1 <= i <= len(pack["cues"]):
            return pack["cues"][i - 1]["seg"]
    return None


def to_ledger(text: str, pack: dict, at: str | None = None) -> dict:
    by_seg: dict[str, list] = {}
    orphans = []
    for seg, item in parse(text, pack):
        seg = seg or _segment_of(item, pack)
        if seg is None:
            orphans.append(item)
        else:
            by_seg.setdefault(seg, []).append({**item, "kind": "note"})
    claims = []
    for s in pack["segments"]:
        claims += to_claims(s["id"], by_seg.get(s["id"], []), start=len(claims))
    lid = pack["lectureId"]
    for i, item in enumerate(orphans, 1):
        # No chapter and no usable citation: recorded so the drop is visible (D1 no-citation).
        claims.append({"id": f"{lid}-body-k{i:03d}", "segmentId": None, "field": f"body/{i - 1}",
                       "order": len(claims), "textKo": item["textKo"], "kind": "lecture",
                       "cites": item["cites"], "status": "pending"})
    return {
        "version": ledger_mod.VERSION, "lectureId": lid, "transcriptSha256": pack["transcriptSha256"],
        "draft": {"by": "notebooklm", "family": "google", "model": "notebooklm", "via": "paste",
                  "at": at or date.today().isoformat(), "rawSha256": hashlib.sha256(text.encode()).hexdigest()},
        "claims": claims,
    }
