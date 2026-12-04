"""`hidden` on extracted cards (CONTRACT §3): the override is the source of truth.

Re-extraction writes the override's `hidden` into the card, so a card edited by hand (or an
override edited without re-extracting) would silently change on the next `ingest extract`.
"""

import re

import yaml

from study_pipeline.check import split_front
from study_pipeline.config import CONTENT, OVERRIDES_DIR

_ID = re.compile(r"\b(?:boost|gyoogle|jbee|jobhope)-[a-z]+-\d{3}\b")


def _cards() -> dict[str, dict]:
    out = {}
    for f in (CONTENT / "questions").rglob("*.md"):
        front, _ = split_front(f.read_text())
        out[front["id"]] = front
    return out


def _hidden_overrides() -> dict[str, dict]:
    out = {}
    for f in OVERRIDES_DIR.glob("*.yaml"):
        for qid, ov in (yaml.safe_load(f.read_text()) or {}).items():
            if isinstance(ov, dict) and "hidden" in ov:
                out[qid] = {**ov["hidden"], "date": str(ov["hidden"]["date"])}
    return out


def test_card_hidden_matches_its_override_exactly():
    cards, ovs = _cards(), _hidden_overrides()
    assert ovs, "no hidden overrides: this check would pass vacuously"
    card_hidden = {qid: c["hidden"] for qid, c in cards.items() if "hidden" in c}
    assert card_hidden == ovs


def test_hidden_reason_points_only_at_cards_that_stay_visible():
    cards, ovs = _cards(), _hidden_overrides()
    for qid, h in ovs.items():
        for ref in _ID.findall(h["reason"]):
            assert ref in cards, f"{qid}: reason names a card that does not exist: {ref}"
            assert "hidden" not in cards[ref], f"{qid}: reason points at {ref}, which is hidden too"
