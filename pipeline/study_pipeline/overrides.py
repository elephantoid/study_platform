"""Reviewed corrections to extracted cards, kept outside content/ so re-extraction keeps them.

One YAML file per extractor (`notes.yaml`, `interview.yaml`), card id -> one of:
    {drop: <id of the card it duplicates>}
    {replace: [{old, new}, ...]}                      `old` must occur exactly once
    {append: <markdown>, followUps: [...], prompt: <question>, author: {model, at, by?}}
    {hidden: {reason, decidedBy, date}}               may sit next to any key but drop
    {review: {by, model, verdict, at, reasons?}}      may sit next to any key but drop
`replace` corrects the source text. `append`, `followUps` and `prompt` are ours, not the source's:
`append` is set apart under its own heading, `prompt` replaces a bare keyword title with an
interview question and keeps the original title in a note, and all three need `author`, which is
recorded in `generation.model` so the reviewer can be chosen from a different model family
(CONTRACT §3).
`author.by` names the tool that wrote them when it is not Claude Code (e.g. antigravity for a
Gemini model). It replaces `generation.by`, so the schema's review gate sees the real author family.
`hidden` is copied to the card's frontmatter; the server and the UI loader leave
such cards out (CONTRACT §3, question `hidden`). The file stays so the decision can be undone.
`review` is the cross-family review record (CONTRACT §3) and is copied to the card's frontmatter
the same way, so re-extraction does not erase it. The schema checks who may review whom.
"""

import re

from pathlib import Path

import yaml

CORRECTED = "\n\n---\n\n_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._"
APPENDED = "\n\n---\n\n### 보강\n\n_아래는 검수에서 덧붙인 내용이며 원문에 없다._\n\n"
REWORDED = "\n\n---\n\n_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「{}」_"
KEYS = {"drop", "replace", "append", "followUps", "prompt", "hidden", "review", "author"}
AUTHORED = {"append", "followUps", "prompt"}
HIDDEN_KEYS = {"reason", "decidedBy", "date"}
REVIEW_KEYS = {"by", "model", "verdict", "at"}
_PROMPT = re.compile(r"\A## 문제\n\n(.*?)\n\n## 해설\n", re.S)


def load(path: Path) -> dict[str, dict]:
    ovs = (yaml.safe_load(path.read_text()) or {}) if path.exists() else {}
    for qid, ov in ovs.items():
        if not ov or (bad := set(ov) - KEYS):
            raise ValueError(f"{qid}: empty override or unknown keys {sorted(bad) if ov else ''}")
        if "drop" in ov and len(ov) > 1:
            raise ValueError(f"{qid}: drop excludes other keys")
        if bool(AUTHORED & set(ov)) != ("author" in ov):
            raise ValueError(f"{qid}: append/followUps/prompt need author, and author needs one of them")
        if "hidden" in ov and (not isinstance(ov["hidden"], dict) or set(ov["hidden"]) != HIDDEN_KEYS):
            raise ValueError(f"{qid}: hidden needs exactly {sorted(HIDDEN_KEYS)}")
        if "review" in ov and (not isinstance(ov["review"], dict) or not REVIEW_KEYS <= set(ov["review"]) <= REVIEW_KEYS | {"reasons"}):
            raise ValueError(f"{qid}: review needs {sorted(REVIEW_KEYS)} and may add reasons")
        if "author" in ov and not {"model", "at"} <= set(ov["author"]) <= {"model", "at", "by"}:
            raise ValueError(f"{qid}: author needs model and at, and may add by")
    return ovs


def require_all_used(ovs: dict[str, dict], seen: set[str]) -> None:
    if stale := sorted(set(ovs) - seen):
        raise ValueError(f"overrides for cards that were not extracted: {stale}")


def apply_replacements(qid: str, text: str, replace: list[dict]) -> str:
    # Fail loudly: a correction that no longer matches means the source moved under it.
    for r in replace:
        if text.count(r["old"]) != 1:
            raise ValueError(f"{qid}: override text must occur exactly once: {r['old'][:60]!r}")
        text = text.replace(r["old"], r["new"])
    return text + CORRECTED if replace else text


def apply_body(qid: str, text: str, ov: dict) -> str:
    text = apply_replacements(qid, text, ov.get("replace", []))
    text = text + APPENDED + ov["append"].strip() if "append" in ov else text
    if "prompt" not in ov:
        return text
    if not (m := _PROMPT.match(text)):
        raise ValueError(f"{qid}: prompt override needs a card that starts with '## 문제' and '## 해설'")
    new = ov["prompt"].strip()
    return text[: m.start(1)] + new + text[m.end(1):] + REWORDED.format(m.group(1).strip())


def apply_front(qid: str, front: dict, ov: dict) -> dict:
    if "hidden" in ov:
        h = ov["hidden"]
        front = {**front, "hidden": {"reason": h["reason"], "decidedBy": h["decidedBy"], "date": str(h["date"])}}
    if "review" in ov:
        front = {**front, "review": {**ov["review"], "at": str(ov["review"]["at"])}}
    if "author" not in ov:
        return front
    gen = front["generation"]
    by = ov["author"].get("by", gen["by"])
    front = {**front, "generation": {**gen, "by": by, "model": f"{gen['model']} + {ov['author']['model']}", "at": str(ov["author"]["at"])}}
    if "followUps" in ov:
        # id and order follow from the position, so they cannot disagree with it.
        front["followUps"] = [{"id": f"{qid}-f{i}", "order": i, **f} for i, f in enumerate(ov["followUps"], 1)]
    return front
