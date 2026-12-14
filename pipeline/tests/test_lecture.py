"""Lecture grounding pipeline (PR 1): evidence pack, claims ledger, deterministic checks, regression harness.

Fixtures are hand-written fake transcripts (tests/fixtures/lecture/); no real caption text is committed.
"""

import copy
import json
import shutil
from pathlib import Path

import pytest

from study_pipeline import cli, config
from study_pipeline.lecture import checks, ledger, pack, regress

FIX = Path(__file__).parent / "fixtures" / "lecture"
LID = "fake-2026au-l01"
S1, S2 = f"{LID}-s01", f"{LID}-s02"


@pytest.fixture
def raw() -> dict:
    return json.loads((FIX / f"{LID}.json").read_text())


@pytest.fixture
def pk(raw) -> dict:
    return pack.build(raw)


def claim(text, cites=(("c0002", "c0004"),), seg=S1, kind="lecture", n=1, field=None, **kw):
    field = field or (f"segments/{seg.rsplit('-', 1)[-1]}/summaryKo/{n}" if seg else f"body/{n}")
    prefix = seg or f"{LID}-{'meta' if kind == 'meta' else 'body'}"
    c = {"id": f"{prefix}-k{n:03d}", "segmentId": seg, "field": field, "order": n, "textKo": text, "kind": kind,
         "cites": [{"from": a, "to": b} for a, b in cites], "status": "pending"}
    c.update(kw)
    return c


def led(pk, *claims) -> dict:
    return {"version": ledger.VERSION, "lectureId": LID, "transcriptSha256": pk["transcriptSha256"],
            "draft": {"by": "claude-code", "via": "api", "at": "2026-12-01"}, "claims": list(claims)}


def only(pk, c, **kw) -> dict:
    out = checks.run(led(pk, c), pk, **kw)
    assert ledger.validate(out) == []  # every output stays a valid ledger
    return out["claims"][0]


def codes(c) -> set[str]:
    return {x["code"] for x in c["checks"]}


# ---------------------------------------------------------------- pack


def test_pack_is_deterministic_and_numbers_cues(raw):
    a, b = pack.build(raw), pack.build(copy.deepcopy(raw))
    assert json.dumps(a, sort_keys=True) == json.dumps(b, sort_keys=True)
    assert [c["id"] for c in a["cues"][:3]] == ["c0001", "c0002", "c0003"]
    assert a["segments"][0] | {} == {"id": S1, "title": "Logistics", "startSec": 0, "endSec": 60, "cueFrom": "c0001", "cueTo": "c0009"}
    assert a["segments"][1]["cueFrom"] == "c0010" and a["segments"][1]["cueTo"] == "c0015"
    assert all(c["seg"] == S2 for c in a["cues"][9:])


def test_pack_hash_pins_cue_text(raw):
    before = pack.build(raw)["transcriptSha256"]
    raw["cues"][3]["t"] += " (edited)"
    assert pack.build(raw)["transcriptSha256"] != before
    raw["segments"][0]["title"] = "Renamed"  # segment metadata is not part of the transcript hash
    raw["cues"][3]["t"] = raw["cues"][3]["t"].removesuffix(" (edited)")
    assert pack.build(raw)["transcriptSha256"] == before


@pytest.mark.parametrize("mutate, msg", [
    (lambda r: r.update(segments=[]), "no segments"),
    (lambda r: r.update(cues=[]), "no cues"),
    (lambda r: r.update(lectureId="../etc"), "bad lectureId"),
    (lambda r: r["segments"][0].update(endSec=70), "overlap"),
])
def test_pack_refuses_bad_input(raw, mutate, msg):
    mutate(raw)
    with pytest.raises(pack.PackError, match=msg):
        pack.build(raw)


def test_pack_text_has_cue_ids_per_segment(pk):
    txt = pack.render_txt(pk).splitlines()
    assert txt[0].startswith(f"# {LID} | track manual/en | sha256 ")
    assert txt[1] == f"## [{S1}] Logistics (00:00.0–01:00.0)"
    assert txt[2] == "[c0001 00:00.0] Welcome to the fake course on toy agents."
    assert f"## [{S2}] Attention (01:00.0–02:00.0)" in txt


def test_cli_pack_writes_outside_repo_and_is_reproducible(monkeypatch, tmp_path):
    monkeypatch.setattr(config, "RAW_DIR", tmp_path)
    (tmp_path / "yt").mkdir()
    shutil.copy(FIX / f"{LID}.json", tmp_path / "yt" / f"{LID}.json")
    assert cli.main(["lecture-pack", "--only", LID]) == 0
    d = tmp_path / "work" / LID / "pack"
    first = {p.name: p.read_bytes() for p in d.iterdir()}
    assert set(first) == {"evidence.json", "evidence.txt"}
    assert cli.main(["lecture-pack", "--only", LID]) == 0
    assert {p.name: p.read_bytes() for p in d.iterdir()} == first


def test_cli_check_writes_checked_ledger(monkeypatch, tmp_path, pk):
    monkeypatch.setattr(config, "RAW_DIR", tmp_path)
    (tmp_path / "yt").mkdir()
    shutil.copy(FIX / f"{LID}.json", tmp_path / "yt" / f"{LID}.json")
    src = tmp_path / "claims.json"
    src.write_text(json.dumps(led(pk, claim("에이전트 구성 요소는 다섯 가지다."), claim("인용이 없다.", cites=(), n=2))))
    assert cli.main(["lecture-check", "--claims", str(src)]) == 0
    [out] = [p for p in (tmp_path / "work" / LID / "checks").glob("*.json") if not p.name.endswith(".coverage.json")]
    got = json.loads(out.read_text())
    assert [c["status"] for c in got["claims"]] == ["pending", "dropped"]
    assert cli.main(["lecture-check", "--claims", str(src)]) == 0  # same input -> same file
    assert sorted(p.name for p in out.parent.iterdir()) == sorted([out.name, f"{out.stem}.coverage.json"])


def test_cli_check_rejects_invalid_ledger(monkeypatch, tmp_path, pk):
    monkeypatch.setattr(config, "RAW_DIR", tmp_path)
    src = tmp_path / "claims.json"
    src.write_text(json.dumps(led(pk, claim("보충 문장", kind="supplement"))))
    assert cli.main(["lecture-check", "--claims", str(src)]) == 1


# ---------------------------------------------------------------- ledger schema


def test_ledger_schema_accepts_minimal(pk):
    assert ledger.validate(led(pk, claim("문장."))) == []


@pytest.mark.parametrize("change, needle", [
    ({"kind": "supplement"}, "kind"),  # owner decision 3: no out-of-lecture sentences
    ({"status": "kept"}, "judges"),  # owner decision 2: kept needs judges
    ({"status": "kept", "judges": [{"family": "openai", "model": "a", "verdict": "supported"},
                                   {"family": "openai", "model": "b", "verdict": "supported"}]}, "different model families"),
    ({"status": "kept", "judges": [{"family": "openai", "model": "a", "verdict": "supported"},
                                   {"family": "google", "model": "b", "verdict": "partial"}]}, "supported"),
    ({"status": "dropped"}, "dropReasons"),
    ({"cites": [{"from": "12", "to": "c0003"}]}, "from"),
    ({"segmentId": "other-2026au-l01-s01"}, "needs segmentId"),
    ({"segmentId": None}, "needs segmentId"),  # would otherwise skip D2
    ({"segmentId": S2}, "needs segmentId"),  # field says s01
])
def test_ledger_schema_rejects(pk, change, needle):
    errs = ledger.validate(led(pk, claim("문장.", **change)))
    assert errs and any(needle in e for e in errs), errs


def test_ledger_kept_with_two_families_is_valid(pk):
    judges = [{"family": "openai", "model": "a", "verdict": "supported"}, {"family": "google", "model": "b", "verdict": "supported"}]
    assert ledger.validate(led(pk, claim("문장.", status="kept", judges=judges))) == []


# ---------------------------------------------------------------- deterministic checks


def test_uncited_claim_is_dropped(pk):
    c = only(pk, claim("에이전트는 다섯 요소로 이뤄진다.", cites=()))
    assert c["status"] == "dropped" and c["dropReasons"] == ["no-citation"]


def test_supported_claim_stays_pending_without_judges(pk):
    c = only(pk, claim("에이전트 구성 요소는 다섯 가지이고 environment 가 포함된다.", cites=(("c0002", "c0004"),)))
    assert c["checks"] == [] and c["status"] == "pending"


def test_terms_alert_on_words_not_in_cited_cues(pk):
    c = only(pk, claim("서브워드는 BPE 로 만든다.", cites=(("c0002", "c0003"),)))
    assert c["status"] == "pending"  # alert, not drop
    assert [(x["check"], x["token"]) for x in c["checks"]] == [("D4", "BPE")]


@pytest.mark.parametrize("text", [
    "Reflexion 논문을 다음 주에 읽는다.",  # aliases.yaml: captions spell it "reflection"
    "SWE-bench 는 코딩 에이전트 평가다.",  # joined words swe + bench
    "Self-Attention 과 query 를 다룬다.",  # case + hyphen normalized, plural tolerant
])
def test_terms_match_spelling_variants(pk, text):
    c = only(pk, claim(text, seg=None, field="body/0", cites=(("c0001", "c0015"),)))
    assert not any(x["check"] == "D4" for x in c["checks"]), c["checks"]


@pytest.mark.parametrize("text, missing", [
    ("평가는 중간 50%, 기말 50% 다.", None),  # "fifty percent"
    ("API 1,600여 개를 모았다.", None),  # "one thousand six hundred"
    ("구성 요소는 다섯 가지다.", None),  # Korean counter vs "five"
    ("구성 요소는 4대 요소다.", "4"),
    ("단계 정확도가 95% 여도 실패한다.", "95"),
])
def test_numbers_against_cited_cues(pk, text, missing):
    c = only(pk, claim(text, cites=(("c0002", "c0008"),)))
    got = [x["token"] for x in c["checks"] if x["check"] == "D5"]
    assert got == ([missing] if missing else []), c["checks"]


def test_window_padding_reaches_neighbouring_cues(pk):
    # c0013 (80 s) cites 2014; ±60 s reaches nothing past 140 s but includes c0010.. so 2014 is found.
    assert only(pk, claim("어텐션은 2014년에 나왔다.", seg=S2, cites=(("c0013", "c0013"),)))["checks"] == []
    far = only(pk, claim("어텐션은 2014년에 나왔다.", seg=S1, cites=(("c0001", "c0001"),)))
    assert "number-not-in-cited-cues" in codes(far)


@pytest.mark.parametrize("cites, seg, code", [
    ((("c0013", "c0014"),), S1, "outside-segment"),  # D2: cites the next chapter (80 s+, beyond 60 + 30)
    ((("c0004", "c0002"),), S1, "range-reversed"),  # D3
    ((("c0005", "c0006"), ("c0002", "c0003")), S1, "ranges-out-of-order"),  # D3
    ((("c0002", "c0004"), ("c0004", "c0005")), S1, "ranges-out-of-order"),  # D3: shared cue
    ((("c0001", "c0009"),), S1, "range-too-long"),  # D1: 0..43.5 s is fine, see next case
    ((("c0001", "c0099"),), S1, "unknown-cue"),  # D1
    ((("c0001", "c0002"),) * 4, S1, "too-many-ranges"),  # D1
])
def test_citation_shape(pk, cites, seg, code):
    cfg = checks.Config(max_range_sec=40) if code == "range-too-long" else checks.Config()
    c = only(pk, claim("문장이다.", cites=cites, seg=seg), cfg=cfg)
    assert c["status"] == "dropped" and code in c["dropReasons"], c["checks"]


def test_segment_tolerance_allows_30s(pk):
    # c0010 starts at 61 s, 1 s into s02; still inside s01 (0..60) ± 30 s.
    assert "outside-segment" not in codes(only(pk, claim("문장이다.", cites=(("c0009", "c0010"),))))


def test_slide_numbers_need_a_pdf_deck(pk):
    text = "슬라이드 5~12장은 구성 요소를 설명한다."
    assert only(pk, claim(text))["dropReasons"] == ["slide-without-deck"]
    homepage = {"syllabus": {"slidesUrl": "https://example.edu/", "deckPageCount": 64}}
    assert only(pk, claim(text), front=homepage)["dropReasons"] == ["slide-without-deck"]
    deck = {"syllabus": {"slidesUrl": "https://example.edu/l01.pdf", "deckPageCount": 10}}
    assert only(pk, claim(text), front=deck)["dropReasons"] == ["slide-beyond-deck"]
    assert only(pk, claim("Slides 3–7 은 요소를 보여 준다."), front=deck)["status"] == "pending"


def test_copy_check_reuses_ingest_check_rule(pk):
    text = "강의 예문: the quick brown fox jumps over the lazy dog near the quiet river bank"
    c = only(pk, claim(text, seg=S2, cites=(("c0012", "c0012"),)))
    assert "copies-transcript" in c["dropReasons"]


def test_meta_claim_needs_meta_source(pk):
    c = only(pk, claim("date: 2025-10-17", kind="meta", seg=None, cites=(), field="syllabus/date"))
    assert c["dropReasons"] == ["meta-unsourced"]
    pk = {**pk, "meta": [{"id": "m01", "kind": "syllabus", "text": "Lecture 1 on 2025-09-26 by A. Lecturer"}]}
    ok = claim("date: 2025-09-26", kind="meta", seg=None, field="syllabus/date")
    ok["cites"] = [{"meta": "m01"}]
    assert only(pk, ok)["status"] == "pending"
    bad = copy.deepcopy(ok)
    bad["textKo"] = "date: 2025-10-17"
    assert only(pk, bad)["dropReasons"] == ["meta-value-not-in-source"]


@pytest.mark.parametrize("text, code", [
    ("첫 문장이다. 둘째 문장이다.", "not-atomic"),
    ("하나; 둘", "not-atomic"),
    ("가" * 201, "too-long"),
    ("보충(강의 밖): 잔차 연결은 학습을 안정시킨다.", "supplement-forbidden"),
])
def test_sentence_shape(pk, text, code):
    assert code in only(pk, claim(text))["dropReasons"]


def test_changed_transcript_drops_everything(pk):
    ledger_ = led(pk, claim("에이전트 구성 요소는 다섯 가지다."))
    ledger_["transcriptSha256"] = "f" * 64
    out = checks.run(ledger_, pk)
    assert out["claims"][0]["dropReasons"] == ["transcript-changed"]


def test_run_does_not_mutate_and_order_alert(pk):
    a = claim("Attention 을 다룬다.", seg=S2, cites=(("c0013", "c0013"),), n=1, field="segments/s02/summaryKo/0")
    a["cites"] = [{"from": "c0015", "to": "c0015"}]  # 100 s
    b = claim("Transformer 를 다룬다.", seg=S2, cites=(("c0010", "c0010"),), n=2, field="segments/s02/summaryKo/1")
    src = led(pk, a, b)
    before = json.dumps(src, sort_keys=True)
    out = checks.run(src, pk)
    assert json.dumps(src, sort_keys=True) == before
    assert "order-not-monotonic" in codes(out["claims"][1])  # 61 s right after 100 s in the same field


def test_coverage_reports_uncited_blocks(pk):
    out = checks.run(led(pk, claim("구성 요소는 다섯 가지다.", cites=(("c0002", "c0004"),))), pk)
    cov = {r["segmentId"]: r for r in checks.coverage(out, pk)}
    assert cov[S1]["cited"] == 3 and cov[S1]["uncitedBlocksSec"] == [30]
    assert cov[S2]["ratio"] == 0.0


# ---------------------------------------------------------------- regression harness


def test_regression_labels_match_the_review_counts():
    lab = regress.load_labels("ddf2e2e")
    by = {}
    for f in lab["findings"]:
        by.setdefault((f["lecture"], f["severity"]), 0)
        by[(f["lecture"], f["severity"])] += 1
    assert by == {("cme295-2025au-l01", "HIGH"): 6, ("cme295-2025au-l01", "MED"): 10, ("cme295-2025au-l01", "LOW"): 7,
                  ("cs329z-2026au-l01", "HIGH"): 9, ("cs329z-2026au-l01", "MED"): 14, ("cs329z-2026au-l01", "LOW"): 8}
    assert set(lab["lectures"]) == {f["lecture"] for f in lab["findings"]}


def test_decompose_splits_fields_into_claims():
    front = {"id": LID, "syllabus": {"date": "2026-01-01", "readingLinks": [{"title": "T", "url": "https://x"}]},
             "segments": [{"id": S1, "title": "제목", "summaryKo": "첫 문장. 둘째 문장.", "slideRange": "Slides 1–3",
                           "slideUnits": [{"slideId": "fake-l01-s01-u01", "slideNumberLabel": "Slides 01–03", "slideTitle": "카드",
                                           "slideVisualBullets": ["불릿 하나", "불릿 둘"], "explanationArticleMd": "해설.",
                                           "keyTakeawayKo": "요점.", "notebookLmPrompt": "질문"}]}]}
    out = regress.decompose(front, "# 제목\n\n본문 하나. 본문 둘.")
    out["transcriptSha256"] = "0" * 64
    assert ledger.validate(out) == []
    fields = [c["field"] for c in out["claims"]]
    assert fields[:2] == ["syllabus/date", "syllabus/readingLinks/0"]
    assert "segments/s01/summaryKo/1" in fields and "segments/s01/units/u01/slideVisualBullets/1" in fields
    assert fields[-2:] == ["body/0", "body/1"]
    assert all(c["cites"] == [] for c in out["claims"])


def test_score_separates_targeted_from_incidental():
    findings = [
        {"id": "a", "severity": "HIGH", "category": "fabricated-slides", "where": ["segments/*/slideRange"]},
        {"id": "b", "severity": "MED", "category": "unsupported", "where": ["segments/s04"], "tokens": ["BPE"]},
        {"id": "c", "severity": "MED", "category": "contradiction", "where": ["segments/s02/units/u01/explanationArticleMd"]},
        {"id": "d", "severity": "LOW", "category": "omission", "where": ["segments/s08"]},
    ]
    hits = [
        {"path": "segments/s01/slideRange", "check": "D6", "code": "slide-without-deck", "level": "drop", "token": "4"},
        {"path": "segments/s04/summaryKo/0", "check": "D4", "code": "term-not-in-cited-cues", "level": "alert", "token": "BPE"},
        {"path": "segments/s02/units/u01/explanationArticleMd/0", "check": "D6", "code": "slide-without-deck", "level": "drop"},
        {"path": "segments/s08/summaryKo/0", "check": "D4", "code": "term-not-in-cited-cues", "level": "alert", "token": "X"},
    ]
    rows = {r["id"]: r for r in regress.score(findings, hits)}
    assert rows["a"]["strict"] and rows["b"]["strict"]
    assert not rows["c"]["strict"] and rows["c"]["incidental"]  # dropped, but for a slide number, not the contradiction
    assert not rows["d"]["strict"] and not rows["d"]["loose"]  # omissions need D10 with real citations


def test_regression_baseline_on_failed_files():
    """Needs the v1 files (ingest lecture-regress --fetch) and both transcripts locally; CI skips."""
    rep = regress.run("ddf2e2e")
    if rep is None:
        pytest.skip("failed files or transcripts not on this machine")
    s = rep["modes"]["segment-cite"]["summary"]
    # Ratchet: the baseline recorded in docs/LECTURE_PIPELINE.md. Raise it when checks improve; never lower it.
    assert s["strictCaught"] >= 15 and s["bySeverity"]["HIGH"]["strict"] >= 7
    assert rep["modes"]["as-is"]["summary"]["claimsDropped"] == rep["modes"]["as-is"]["summary"]["claims"]


@pytest.mark.parametrize("text, has, hasnt", [
    ("one thousand six hundred apis", {"1600"}, set()),
    ("two and three", {"2", "3"}, {"5"}),
    ("twenty one layers", {"21"}, set()),
    ("one two three", {"1", "2", "3"}, {"6"}),
    ("a hundred and five", {"105"}, set()),
    ("the fifth session", {"5"}, set()),
    ("on 2025-09-26 we met", {"2025-09-26"}, {"2025"}),
    ("trained a 7 billion parameter model", {"7000000000", "7"}, {"70"}),  # digits + scale word
    ("1.5 million users", {"1500000"}, set()),
])
def test_evidence_numbers(text, has, hasnt):
    got = checks.evidence_numbers(text)
    assert has <= got and not (hasnt & got), got


@pytest.mark.parametrize("text, want", [
    ("70억 파라미터 모델이다.", ["7000000000"]),  # not 70: a bare 70 in the cues must not back 70억
    ("3만 명이 썼다.", ["30000"]),
    ("1.1억 개, 2천 개다.", ["110000000", "2000"]),
    ("API 1,600개다.", ["1600"]),
])
def test_claim_numbers_carry_korean_scale_units(text, want):
    assert checks.numbers(text) == want


@pytest.mark.parametrize("cue, alert", [("7 billion", False), ("seventy", True), ("7 million", True)])
def test_korean_scale_matches_only_the_same_value(cue, alert):
    w = checks.Window(f"they trained a {cue} parameter model")
    assert (checks.numbers("70억 파라미터 모델을 학습시켰다.")[0] not in w.nums) is alert


def test_acronym_needs_content_words():
    assert checks.Window("we use natural language processing here").has_term("NLP", {})
    assert not checks.Window("you go read us the paper").has_term("GRU", {})


@pytest.mark.parametrize("commit, path", [
    ("ddf2e2e", "../../etc/passwd"),
    ("ddf2e2e", "/abs/content/lectures/x/x-l01.md"),
    ("--output=x", "content/lectures/cme295/cme295-2025au-l01.md"),
])
def test_regress_refuses_paths_outside_raw(commit, path):
    with pytest.raises(ValueError):
        regress.failure_path(commit, path)
