"""P5 file-level cross review (lecture-xreview@1). Fake `ai`; no model calls."""

import json
import shutil

from study_pipeline import cli, config
from study_pipeline.lecture import judge, xreview
from study_pipeline.lecture import run as run_mod

from test_lecture import FIX, LID
from test_lecture_judge import fake_ai  # noqa: F401  (fixture)


def _judged(fake_ai):  # noqa: F811
    (config.RAW_DIR / "yt").mkdir(parents=True)
    shutil.copy(FIX / f"{LID}.json", config.RAW_DIR / "yt" / f"{LID}.json")
    rep = run_mod.run(LID, judge.AiRunner(), max_calls=20)
    return rep["dir"] + "/judged.json"


def test_reviewer_is_never_the_drafter_family():
    assert xreview.reviewer_for({"draft": {"family": "anthropic"}}).family == "openai"
    assert xreview.reviewer_for({"draft": {"family": "openai"}}).family == "anthropic"


def test_prompt_has_kept_sentences_whole_transcript_and_known_errors(fake_ai):  # noqa: F811
    from study_pipeline.lecture import ledger, pack
    led = ledger.load(__import__("pathlib").Path(_judged(fake_ai)))
    pk = pack.load(LID)
    p = xreview.render_prompt(led, pk, ["옛 오류 하나"])
    kept = xreview.kept(led)
    assert kept and all(c["id"] in p for c in kept)
    assert all(c["id"] not in p for c in led["claims"] if c["status"] != "kept")
    assert f"[{pk['cues'][-1]['id']} " in p and "- 옛 오류 하나" in p and p.count(":transcript>>") == 2


def test_xreview_cli_calls_once_then_caches(fake_ai):  # noqa: F811
    path = _judged(fake_ai)
    n = len(fake_ai())
    assert cli.main(["lecture-xreview", "--only", LID, "--judged", path, "--max-calls", "1"]) == 0  # fake: [] -> HIGH 0
    assert fake_ai()[n:] == ["plan"]
    out = next((config.RAW_DIR / "work" / LID / "xreview").glob("*.json"))
    assert json.loads(out.read_text())["counts"] == {"HIGH": 0, "MED": 0, "LOW": 0}
    assert cli.main(["lecture-xreview", "--only", LID, "--judged", path]) == 0  # cached: no budget, no call
    assert len(fake_ai()) == n + 1


def test_parse_keeps_only_known_severities_and_ids():
    got = xreview.parse_reply('[{"id":"a","severity":"HIGH","why":"x"},{"id":"zz","severity":"MED","why":"y"},'
                              '{"id":"a","severity":"CRIT"}]', {"a"})
    assert [(f["id"], f["severity"]) for f in got] == [("a", "HIGH"), (None, "MED")]


def test_known_findings_come_from_regression_labels():
    assert len(xreview.known_findings("cs329z-2026au-l01")) == 9
    assert xreview.known_findings("cs329z-2026au-l02") == []


def test_cache_key_changes_with_transport_so_pre_fix_reviews_are_not_replayed(monkeypatch):
    """Reviews made while `ai` broke Korean at 16 KB stdin chunks (ai-harness before 96aaf1a) must not
    be replayed: the reviewer saw broken sentences. The transport version is part of the key."""
    led = {"draft": {"family": "anthropic"}, "claims": [
        {"id": "x-l01-s01-k001", "status": "kept", "kind": "lecture", "textKo": "가", "cites": [], "order": 0, "segmentId": "x-l01-s01"}]}
    pk = {"transcriptSha256": "0" * 64}
    rev = xreview.reviewer_for(led)
    now = xreview.cache_key(rev, led, pk)
    monkeypatch.setattr(xreview, "TRANSPORT", "stdin-raw@0")
    assert xreview.cache_key(rev, led, pk) != now
