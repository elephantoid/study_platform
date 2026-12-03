"""Model-assisted labels (cheap labeler -> blind stronger verifier -> owner audit). Fake `ai`; no model calls."""

import json

import pytest

from study_pipeline import cli, config
from study_pipeline.lecture import autolabel, judge, sample

from test_lecture_draft import _judged, pk, raw_dir  # noqa: F401  (fixtures)
from test_lecture_judge import fake_ai  # noqa: F401


@pytest.fixture
def sheet(pk, raw_dir, tmp_path):  # noqa: F811
    led = _judged(pk, kept=12, dis=2, drop=6)
    texts = {"k002": "NOPE 자막에 없는 문장", "k003": "LOWC 애매한 문장", "k004": "FLIP LOWC 판정이 갈리는 문장", "k015": "NOPE 버린 문장"}
    for c in led["claims"]:
        for suf, t in texts.items():
            if c["id"].endswith(suf):
                c["textKo"] = t
    src = tmp_path / "judged.json"
    src.write_text(json.dumps(led, ensure_ascii=False))
    assert cli.main(["lecture-sample", "--judged", str(src), "--name", "t-auto"]) == 0
    return config.RAW_DIR / "work" / "labels" / "t-auto"


def test_label_verify_report_and_audit(sheet, raw_dir):  # noqa: F811
    assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", "label", "--estimate"]) == 0
    assert raw_dir() == []
    assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", "label", "--max-calls", "1"]) == 1  # 20 items = 2 batches
    assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", "label", "--max-calls", "2"]) == 0
    assert raw_dir() == ["scout", "scout"]
    items, key = autolabel.load_items(sheet)
    _, why = autolabel.to_verify(items)
    reasons = {autolabel.answer(i, autolabel.LABELER)["label"] + ":" + i.status: why.get(i.sid) for i in items}
    assert reasons["X:kept"] == "disagree"  # NOPE kept sentence: the labeler disagrees with the pipeline
    assert "low-confidence" in why.values()
    assert sum(v == "audit" for v in why.values()) == round((len(items) - sum(v != "audit" for v in why.values())) * 0.2)
    assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", "verify", "--max-calls", "2"]) == 0
    assert raw_dir().count("review") >= 1
    rep = json.loads((sheet / "auto" / "report.json").read_text())
    assert rep["basis"].startswith("model-assisted estimate")
    assert rep["familyOverlap"]["verifier"].startswith("anthropic")
    comb = json.loads((sheet / "auto" / "combined.json").read_text())
    flip = next(r for r in comb["rows"] if r["outcome"] == "disputed")
    assert flip["first"]["label"] == "O" and flip["second"]["label"] == "X" and flip["sid"] not in comb["final"]
    audit = json.loads((sheet / "audit" / "key.json").read_text())["items"]
    assert sum(v["outcome"] == "disputed" for v in audit.values()) == rep["outcomes"]["disputed"]
    md = (sheet / "audit" / "sheet.md").read_text()
    assert "disputed" not in md and "agreed" not in md  # owner never sees the model labels


def test_audit_metrics_from_owner(sheet, raw_dir):  # noqa: F811
    for stage in ("label", "verify"):
        assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", stage, "--max-calls", "3"]) == 0
    key = json.loads((sheet / "audit" / "key.json").read_text())["items"]
    md = (sheet / "audit" / "sheet.md").read_text()
    for aid, it in key.items():  # owner flips exactly one agreed label, sides with the verifier on disputes
        lab = it["second"] if it["outcome"] == "disputed" else it["model"]
        if it["outcome"] == "agreed" and aid == min(a for a, v in key.items() if v["outcome"] == "agreed"):
            lab = "X" if lab == "O" else "O"
        head = md.index(f"## {aid} ·")
        cut = md.index("판정: ", head)
        md = md[:cut] + f"판정: {lab}" + md[cut + len("판정: "):]
    (sheet / "audit" / "sheet.md").write_text(md)
    m = autolabel.audit_metrics(sheet / "audit", sheet / "audit" / "sheet.md")
    assert m["agreedWrong"] == 1 and m["disputedOwnerSidedWithVerifier"] == m["disputedAudited"] >= 1
    assert m["ownerCorrected"]["labelsChanged"] >= 1 and m["ownerCorrected"]["metrics"]["labelled"] >= len(key)


def test_audit_metrics_accept_a_partial_sheet(sheet, raw_dir, tmp_path):  # noqa: F811
    """The owner may fill only the disputed cards, in a sheet that keeps the card IDs of sheet.md."""
    for stage in ("label", "verify"):
        assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", stage, "--max-calls", "3"]) == 0
    key = json.loads((sheet / "audit" / "key.json").read_text())["items"]
    dis = sorted(a for a, v in key.items() if v["outcome"] == "disputed")
    part = tmp_path / "disputed.md"
    # owners write lower case and irregular spacing ("판정:o", "판정 : x")
    part.write_text("".join(f"## {a} · x\n\n> 문장\n\n{'판정:' if n % 2 else '판정 : '}{key[a]['second'].lower()}\n\n"
                            for n, a in enumerate(dis)))
    m = autolabel.audit_metrics(sheet / "audit", part)
    assert m["audited"] == len(dis) and m["agreedAudited"] == 0 and m["agreedErrorRate"] is None
    assert m["notAudited"]["disputed"] == 0 and m["notAudited"]["agreed"] == sum(v["outcome"] == "agreed" for v in key.values())
    assert m["disputedOwnerSidedWithVerifier"] == len(dis)
    assert "ownerCorrected" in m and "disputedOwnerAgreedWithPipeline" in m
    assert cli.main(["lecture-label", "--sheet", str(sheet), "--audit-labels", str(part)]) == 0
    (tmp_path / "bad.md").write_text("## A999 · x\n\n판정: O\n")
    with pytest.raises(ValueError, match="A999"):
        autolabel.audit_metrics(sheet / "audit", tmp_path / "bad.md")


def test_labeler_answer_from_wrong_family_is_not_used(pk, sheet, raw_dir, monkeypatch):  # noqa: F811
    monkeypatch.setattr(autolabel, "LABELER", judge.Judge("scout", "google", "x"))
    items, _ = autolabel.load_items(sheet)
    st = autolabel.ask(items, autolabel.LABELER, judge.AiRunner(), 2)
    assert len(st["errors"]) == len(items) and all("expected google" in e for e in st["errors"].values())
    assert autolabel.plan(items, autolabel.LABELER)  # nothing cached


def test_label_prompt_never_reveals_the_pipeline_decision(pk, sheet, raw_dir):  # noqa: F811
    items, _ = autolabel.load_items(sheet)
    p = autolabel.render_prompt([(i.sid, i.claim, i.pack) for i in items[:3]])
    for word in ("kept", "dropped", "supported", "judge", "verdict"):
        assert word not in p.lower()
    assert "[c0002]" in p


def test_parse_and_evidence_check():
    got = autolabel.parse_reply('[{"id": "S001", "label": "o", "evidence": ["c0002", "bad"], "confidence": 3}]', ["S001"])
    assert got["S001"] == {"label": "O", "confidence": 1.0, "evidence": ["c0002"], "why": ""}
    with pytest.raises(autolabel.LabelParseError):
        autolabel.parse_reply("[]", ["S001"])
    c = {"cites": [{"from": "c0100", "to": "c0105"}]}
    assert autolabel._evidence_ok(["c0110"], c) and not autolabel._evidence_ok(["c0300"], c)


def test_sample_key_records_sources(sheet):
    key = json.loads((sheet / "key.json").read_text())
    assert key["sources"] and key["sources"][0].endswith("judged.json")
    assert sample.read_labels(sheet / "sheet.md") == {}


def test_two_runs_of_one_lecture_feed_one_sheet(pk, raw_dir, tmp_path):  # noqa: F811
    a, b = _judged(pk, kept=3, dis=0, drop=0), _judged(pk, kept=6, dis=0, drop=0)
    b["claims"] = b["claims"][3:]  # second run: other claims of the same lecture
    pa, pb = tmp_path / "a.json", tmp_path / "b.json"
    pa.write_text(json.dumps(a, ensure_ascii=False))
    pb.write_text(json.dumps(b, ensure_ascii=False))
    assert cli.main(["lecture-sample", "--judged", str(pa), str(pb), "--name", "t-two"]) == 0
    items, _ = autolabel.load_items(config.RAW_DIR / "work" / "labels" / "t-two")
    assert len(items) == 6


FULL = "  agy-claude   5시간 24/24   주간 78/120\n  codex        5시간 10/40   주간 98/240\n  claude-max   5시간 0/16   주간 0/80"


def test_pool_order_agy_then_codex_then_claude():
    from study_pipeline.lecture.judge import parse_pools, pick
    pools = parse_pools("\x1b[1m풀\x1b[0m\n  agy-claude   5시간 22/24   주간 78/120\n  codex        5시간 \x1b[33m39/40\x1b[0m   주간 98/240\n"
                        "  claude-max   5시간 6/16   주간 16/80\n")
    assert pools["codex"] == (39.0, 40.0, 98.0, 240.0)
    v = autolabel.VERIFIER
    assert pick(v, pools).pool == "agy-claude"  # 22 + 2 <= 24
    assert pick(v, pools, calls=2).pool == "claude-max"  # agy needs 4, codex only has 1 left
    pools["codex"] = (10.0, 40.0, 98.0, 240.0)
    assert pick(v, pools, calls=2).pool == "codex"
    pools["claude-max"] = (16.0, 16.0, 16.0, 80.0)
    pools["codex"] = (40.0, 40.0, 98.0, 240.0)
    assert pick(v, pools, calls=2) is None
    assert pick(v, {}).pool == "agy-claude"  # no stat: let ai-harness decide


def test_verifier_falls_to_codex_when_agy_is_full(sheet, raw_dir, monkeypatch):  # noqa: F811
    assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", "label", "--max-calls", "2"]) == 0
    monkeypatch.setenv("FAKE_AI_STAT", FULL)
    assert cli.main(["lecture-label", "--sheet", str(sheet), "--stage", "verify", "--max-calls", "2"]) == 0
    assert "plan" in raw_dir()  # codex answered
    rep = json.loads((sheet / "auto" / "report.json").read_text())
    assert set(rep["verifierModels"]) == {"gpt-6.2-sol"}
