"""Drafter, NotebookLM paste, lecture-run and the label sheet (PR 3). Fake `ai`; no model calls."""

import json
import shutil

import pytest

from study_pipeline import cli, config
from study_pipeline.lecture import draft, judge, ledger, pack, paste, sample
from study_pipeline.lecture import run as run_mod

from test_lecture import FIX, LID, S1, S2
from test_lecture_judge import fake_ai  # noqa: F401  (fixture)


@pytest.fixture(autouse=True)
def one_chapter_per_call(monkeypatch):
    """The tests below were written per chapter; grouping has its own tests (test_draft_groups_*)."""
    monkeypatch.setattr(draft, "GROUP_SEC", 0)


@pytest.fixture
def pk():
    return pack.build(json.loads((FIX / f"{LID}.json").read_text()))


@pytest.fixture
def raw_dir(fake_ai):  # noqa: F811
    (config.RAW_DIR / "yt").mkdir(parents=True)
    shutil.copy(FIX / f"{LID}.json", config.RAW_DIR / "yt" / f"{LID}.json")
    return fake_ai


# ---------------------------------------------------------------- drafter


def test_draft_prompt_is_fixed_and_chapter_only(pk):
    seg = pk["segments"][0]
    p = draft.render_prompt(pk, seg)
    assert "If you cannot cite it, do not write it." in p and "보충" in p
    assert "[c0001 00:00] Welcome to the fake course on toy agents." in p
    assert "[c0010" not in p  # next chapter's cues never reach the drafter
    assert p.count(":excerpt>>") == 2


def test_draft_records_family_and_judges_exclude_it(pk, raw_dir):
    led, st = draft.run(pk, judge.AiRunner(), max_calls=2, at="2026-12-02")
    assert ledger.validate(led) == []
    assert {k: led["draft"][k] for k in ("by", "family", "via", "promptId")} == {
        "by": "ai-harness", "family": "anthropic", "via": "api", "promptId": draft.PROMPT_ID}
    assert {j.family for j in judge.judges_for(led)} == {"google", "openai"}
    assert (st.ok, st.cached) == (2, 0) and raw_dir() == ["review", "review"]
    fields = [c["field"] for c in led["claims"] if c["segmentId"] == S1]
    assert fields == ["segments/s01/summaryKo/0", "segments/s01/notes/0", "segments/s01/notes/1"]
    again, st2 = draft.run(pk, judge.AiRunner(), max_calls=0, at="2026-12-02")  # cached: zero calls
    assert again == led and st2.cached == 2 and len(raw_dir()) == 2


def test_draft_garbage_reply_leaves_chapter_empty(pk, raw_dir, monkeypatch):
    monkeypatch.setenv("FAKE_AI_MODE", "garbage")
    led, st = draft.run(pk, judge.AiRunner(), max_calls=2, only={S1})
    assert led["claims"] == [] and "unparseable" in st.failedSegments[S1]
    assert st.ok == 2 and len(raw_dir()) == 2  # one retry, then give up
    led, st = draft.run(pk, judge.AiRunner(), max_calls=1, only={S1})
    assert st.ok == 1  # the retry never goes past the budget
    assert draft.plan(pk, only={S1})  # not cached: asked again next time


def test_draft_rejects_answer_from_other_family(pk, raw_dir, monkeypatch):
    monkeypatch.setattr(draft, "DEFAULT_DRAFTER", draft.Drafter("plan", "anthropic", "x"))  # plan answers as codex
    led, st = draft.run(pk, judge.AiRunner(), max_calls=2, drafter=draft.DEFAULT_DRAFTER, only={S1})
    assert led["claims"] == [] and "expected anthropic" in st.failedSegments[S1]


def test_draft_budget_refuses_before_calling(pk, raw_dir):
    with pytest.raises(judge.BudgetError):
        draft.run(pk, judge.AiRunner(), max_calls=1)
    assert raw_dir() == []


@pytest.mark.parametrize("text, n", [("[]", None), ("nope", None), ('[{"textKo": "문장", "cites": [{"from": "x", "to": "c0001"}]}]', 1)])
def test_draft_parse(text, n):
    if n is None:
        with pytest.raises(draft.DraftParseError):
            draft.parse_reply(text)
    else:
        assert draft.parse_reply(text) == [{"kind": "note", "textKo": "문장", "cites": []}]  # bad cite dropped -> D1 later


# ---------------------------------------------------------------- NotebookLM paste

PASTE = f"""## [{S1}] Logistics
- 에이전트 구성 요소는 다섯 가지다. [c0002–c0004]
1. 평가는 중간 50%, 기말 50% 다 [c0005-c0005, c0006~c0006] [1]
* 인용 없는 문장이다.
## 다른 제목
{{"segmentId": "{S2}", "textKo": "트랜스포머를 다룬다.", "cites": [{{"from": "c0010", "to": "c0010"}}]}}
어텐션은 2014년에 나왔다. [c0013]
"""


def test_paste_parser_reads_every_shape(pk):
    items = paste.parse(PASTE, pk)
    assert [(s, i["textKo"], i["cites"]) for s, i in items] == [
        (S1, "에이전트 구성 요소는 다섯 가지다.", [{"from": "c0002", "to": "c0004"}]),
        (S1, "평가는 중간 50%, 기말 50% 다", [{"from": "c0005", "to": "c0005"}, {"from": "c0006", "to": "c0006"}]),
        (S1, "인용 없는 문장이다.", []),
        (S2, "트랜스포머를 다룬다.", [{"from": "c0010", "to": "c0010"}]),
        (None, "어텐션은 2014년에 나왔다.", [{"from": "c0013", "to": "c0013"}]),  # "## 다른 제목" resets the chapter
    ]


def test_paste_ledger_assigns_chapter_by_cite_and_judges_skip_google(pk):
    led = paste.to_ledger(PASTE, pk, at="2026-12-02")
    assert ledger.validate(led) == []
    assert led["draft"]["family"] == "google" and {j.family for j in judge.judges_for(led)} == {"openai", "anthropic"}
    by = {c["textKo"]: c for c in led["claims"]}
    assert by["어텐션은 2014년에 나왔다."]["segmentId"] == S2
    from study_pipeline.lecture import checks
    out = checks.run(led, pk)
    assert {c["textKo"]: c["status"] for c in out["claims"]}["인용 없는 문장이다."] == "dropped"


def test_paste_unknown_chapter_and_no_cite_goes_to_body(pk):
    led = paste.to_ledger("그냥 문장이다.", pk)
    assert led["claims"][0]["segmentId"] is None and led["claims"][0]["field"] == "body/0"
    assert ledger.validate(led) == []


# ---------------------------------------------------------------- lecture-run


def test_run_chains_stages_and_is_cached(raw_dir, capsys):
    assert cli.main(["lecture-run", "--only", LID, "--estimate"]) == 0
    assert "estimate draft 2 + judges ≤ 2 = 4 calls" in capsys.readouterr().out
    assert cli.main(["lecture-run", "--only", LID, "--max-calls", "3"]) == 1  # over the upper bound: refuses
    assert raw_dir() == []
    assert cli.main(["lecture-run", "--only", LID, "--max-calls", "4"]) == 0
    calls = raw_dir()
    assert calls.count("review") == 3 and calls.count("plan") == 1  # draft 2 (sonnet) + one batch each for gemini and codex
    [d] = (config.RAW_DIR / "work" / LID / "run").iterdir()
    assert {p.name for p in d.iterdir()} == {"draft.json", "checked.json", "judged.json", "report.json"}
    rep = json.loads((d / "report.json").read_text())
    assert rep["status"] == {"dropped": 2, "kept": 4} and rep["checkDropReasons"] == {"no-citation": 2}
    assert rep["judges"] == ["review:google", "plan:openai"]
    stages = ("draft.json", "checked.json", "judged.json")
    before = {n: (d / n).read_bytes() for n in stages}
    assert cli.main(["lecture-run", "--only", LID, "--max-calls", "0"]) == 0  # all cached: no budget needed
    assert len(raw_dir()) == 4 and {n: (d / n).read_bytes() for n in stages} == before
    assert json.loads((d / "report.json").read_text())["calls"]["judgeCachedAnswers"] == 8


def test_run_from_paste(raw_dir, tmp_path):
    f = tmp_path / "nb.md"
    f.write_text(PASTE)
    rep = run_mod.run(LID, judge.AiRunner(), max_calls=4, paste_file=f)
    assert rep["drafter"]["via"] == "paste" and rep["judges"] == ["plan:openai", "review:anthropic"]
    assert rep["calls"]["draftOk"] == 0 and rep["calls"]["judgeOk"] == 2  # batches span segments


# ---------------------------------------------------------------- label sheet


def _judged(pk, kept, dis, drop):
    claims = []
    mk = lambda i, st, reasons, verdicts: {  # noqa: E731
        "id": f"{S1}-k{i:03d}", "segmentId": S1, "field": f"segments/s01/notes/{i}", "order": i, "textKo": f"문장 {i}",
        "kind": "lecture", "cites": [{"from": "c0002", "to": "c0003"}], "status": st,
        "judges": [{"family": "google", "model": "g", "verdict": verdicts[0]}, {"family": "openai", "model": "o", "verdict": verdicts[1]}],
        **({"dropReasons": reasons} if reasons else {})}
    i = 0
    for _ in range(kept):
        i += 1
        claims.append(mk(i, "kept", None, ("supported", "supported")))
    for _ in range(dis):
        i += 1
        claims.append(mk(i, "dropped", ["judge-partial", "judges-disagree"], ("supported", "partial")))
    for _ in range(drop):
        i += 1
        claims.append(mk(i, "dropped", ["judge-unsupported"], ("unsupported", "unsupported")))
    return {"version": ledger.VERSION, "lectureId": LID, "transcriptSha256": pk["transcriptSha256"],
            "draft": {"by": "ai-harness", "family": "anthropic", "via": "api", "at": "2026-12-02"}, "claims": claims}


def test_sample_strata_hide_the_verdict_and_are_deterministic(pk, tmp_path):
    led = _judged(pk, kept=200, dis=7, drop=100)
    a, b = sample.build([(led, pk)]), sample.build([(led, pk)])
    assert a == b
    strata = [v["stratum"] for v in a["key"]["items"].values()]
    assert (strata.count("kept"), strata.count("disagree"), strata.count("dropped")) == (150, 7, 60)
    assert a["key"]["population"] == {"kept": 200, "disagree": 7, "dropped": 100}
    assert set(a["rows"][0]) == {"sampleId", "lectureId", "textKo", "evidence", "link", "label"}  # no stratum/verdict
    assert "[c0002 00:04] Today we will look at five components of an agent." in a["rows"][0]["evidence"]
    d = sample.write(a, "t1", root=tmp_path)
    assert {p.name for p in d.iterdir()} == {"sheet.md", "sheet.csv", "key.json"}
    assert "supported" not in (d / "sheet.md").read_text() and "kept" not in (d / "sheet.csv").read_text()


def test_labels_from_markdown_and_csv_give_metrics(pk, tmp_path):
    sh = sample.build([(_judged(pk, kept=10, dis=2, drop=4), pk)])
    d = sample.write(sh, "t2", root=tmp_path)
    key = sh["key"]
    md = (d / "sheet.md").read_text()
    for sid, it in key["items"].items():  # owner: kept all O except one X; dropped all X; disagree O
        lab = {"kept": "O", "disagree": "O", "dropped": "X"}[it["stratum"]]
        if it["claimId"].endswith("k001"):
            lab = "X"
        md = md.replace(f"## {sid} ·", f"## {sid} ·", 1)
        head = md.index(f"## {sid} ·")
        cut = md.index("판정: ", head)
        md = md[:cut] + f"판정: {lab}" + md[cut + len("판정: "):]
    (d / "sheet.md").write_text(md)
    labels = sample.read_labels(d / "sheet.md")
    assert len(labels) == 16
    m = sample.metrics(key, labels)
    assert m["keptPrecision"]["k"] == 9 and m["keptPrecision"]["n"] == 10
    assert m["overDrop"] == {"k": 2, "n": 6, "rate": 0.3333, "ci95": m["overDrop"]["ci95"]}
    assert m["unsupportedRecall"] == round(4 / (4 + 1), 4)
    rows = list(__import__("csv").DictReader(open(d / "sheet.csv")))
    rows[0]["label"] = "o"
    with open(d / "sheet.csv", "w", newline="") as f:
        w = __import__("csv").DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    assert sample.read_labels(d / "sheet.csv") == {rows[0]["sampleId"]: "O"}


def test_wilson_bounds():
    lo, hi = sample.wilson(150, 150)
    assert hi == 1.0 and 0.97 < lo < 0.98
    assert sample.wilson(0, 0) == (0.0, 1.0)


def test_draft_caps_are_enforced(pk):
    seg = pk["segments"][0]  # 60 s -> cap 3 notes
    items = [{"kind": "summary", "textKo": f"s{i}", "cites": []} for i in range(4)] + \
            [{"kind": "note", "textKo": f"n{i}", "cites": []} for i in range(5)]
    got = draft.capped(items, seg)
    assert [i["textKo"] for i in got] == ["s0", "s1", "n0", "n1", "n2"]


def test_draft_repairs_only_the_missing_opening_quote():
    bad = '[{"kind":"note","textKo":단어 수준 토큰화다.","cites":[{"from":"c0001","to":"c0002"}]}]'
    assert draft.parse_reply(bad)[0]["textKo"] == "단어 수준 토큰화다."
    with pytest.raises(draft.DraftParseError):
        draft.parse_reply('[{"kind":"note","textKo":"열린 따옴표만 있다,"cites":[]}]')


def test_failed_reply_is_recovered_without_a_call(pk, raw_dir):
    seg = pk["segments"][0]
    key = draft.cache_key(draft.DEFAULT_DRAFTER, pk, seg["id"])
    p = config.RAW_DIR / "work" / "draft-failed" / f"{key}.txt"
    p.parent.mkdir(parents=True)
    p.write_text('[{"kind":"note","textKo":문장이다.","cites":[{"from":"c0002","to":"c0003"}]}]')
    assert draft.plan(pk, only={seg["id"]}) == []
    led, st = draft.run(pk, judge.AiRunner(), max_calls=0, only={seg["id"]})
    assert [c["textKo"] for c in led["claims"]] == ["문장이다."] and raw_dir() == []


def test_run_rejects_unknown_segment_ids(raw_dir):
    assert cli.main(["lecture-run", "--only", LID, "--segments", f"{S1} {S2}", "--estimate"]) == 2
    assert cli.main(["lecture-run", "--only", LID, "--segments", "other-2026au-l01-s01", "--estimate"]) == 2


def test_drafter_falls_to_codex_and_judges_follow(pk, raw_dir, monkeypatch):
    monkeypatch.setenv("FAKE_AI_STAT", "  agy-claude   5시간 24/24   주간 78/120\n  codex        5시간 0/40   주간 0/240\n"
                                       "  claude-max   5시간 0/16   주간 0/80\n  agy-gemini   5시간 0/60   주간 0/500")
    d = draft.choose(pk, judge.AiRunner())
    assert d.family == "openai"
    rep = run_mod.run(LID, judge.AiRunner(), max_calls=6, drafter=d)
    assert rep["drafter"]["family"] == "openai" and rep["judges"] == ["review:google", "review:anthropic"]


def test_drafter_keeps_a_fully_cached_route(pk, raw_dir, monkeypatch):
    draft.run(pk, judge.AiRunner(), max_calls=2)  # Sonnet drafts everything
    monkeypatch.setenv("FAKE_AI_STAT", "  agy-claude   5시간 24/24   주간 78/120\n  codex        5시간 0/40   주간 0/240")
    assert draft.choose(pk, judge.AiRunner()) == draft.DEFAULT_DRAFTER  # no new call needed, family unchanged


# ---------------------------------------------------------------- lecture-draft@2 chapter groups


def test_draft_groups_consecutive_chapters_within_limit(pk, monkeypatch):
    monkeypatch.setattr(draft, "GROUP_SEC", 10**6)
    assert [[s["id"] for s in g] for g in draft.groups(pk)] == [[S1, S2]]
    monkeypatch.setattr(draft, "GROUP_SEC", 0)
    assert [[s["id"] for s in g] for g in draft.groups(pk)] == [[S1], [S2]]


def test_draft_group_prompt_has_chapter_headers_and_textbook_rule(pk):
    p = draft.render_prompt(pk, draft.groups(pk, group_sec=10**6)[0])
    assert f"## {S1} " in p and f"## {S2} " in p and "(summary 2, notes at most 3)" in p
    assert "화자는" in p and "Textbook prose" in p and '"seg"' in p


def test_split_items_prefers_own_seg_then_first_cite(pk):
    grp = draft.groups(pk, group_sec=10**6)[0]
    c2 = next(c["id"] for c in pk["cues"] if c["seg"] == S2)
    items = [{"seg": S2, "kind": "note", "textKo": "a", "cites": []},
             {"seg": "nope", "kind": "note", "textKo": "b", "cites": [{"from": c2, "to": c2}]},
             {"kind": "note", "textKo": "c", "cites": []}]
    per = draft.split_items(pk, grp, items)
    assert [i["textKo"] for i in per[S2]] == ["a", "b"] and [i["textKo"] for i in per[S1]] == ["c"]
    assert all("seg" not in i for i in per[S1] + per[S2])


def test_draft_salvages_objects_around_a_broken_one():
    bad = ('[{"seg":"x-s01","kind":"summary","textKo":"첫 문장이다.","cites":[{"from":"c0001","to":"c0002"}]},'
           '{"seg":"x-s01","kind":"summary","textKo":","cites":[{"from":"c0003","to":"c0004"}]},'
           '{"seg":"x-s01","kind":"note","textKo":"깨진 � 글자다.","cites":[]},'
           '{"seg":"x-s02","kind":"note","textKo":"셋째 문장이다.","cites":[{"from":"c0005","to":"c0005"}]}]')
    got = draft.parse_reply(bad)
    assert [(i["seg"], i["textKo"]) for i in got] == [("x-s01", "첫 문장이다."), ("x-s02", "셋째 문장이다.")]


def test_draft_asks_once_more_for_chapters_a_group_reply_skipped(pk, raw_dir, monkeypatch):
    monkeypatch.setattr(draft, "GROUP_SEC", 10**6)
    # The fake drafter cites only the first chapter of its prompt and sends no `seg` (a lazy group reply).
    led, st = draft.run(pk, judge.AiRunner(), max_calls=3, at="2026-12-10")
    assert led["draft"]["promptId"] == "lecture-draft@2" and ledger.validate(led) == []
    assert raw_dir() == ["review", "review"]  # the group, then its skipped chapter alone
    assert {c["segmentId"] for c in led["claims"] if c["cites"]} == {S1, S2} and not st.failedSegments
    assert draft.plan(pk) == []
    again, st2 = draft.run(pk, judge.AiRunner(), max_calls=0, at="2026-12-10")
    assert again == led and len(raw_dir()) == 2


def test_drafter_with_a_partial_cache_finishes_the_lecture(pk, raw_dir, monkeypatch):
    draft.run(pk, judge.AiRunner(), max_calls=1, only={S1})  # Sonnet drafted one chapter
    monkeypatch.setenv("FAKE_AI_STAT", "  agy-claude   5시간 24/24   주간 78/120\n  codex        5시간 0/40   주간 0/240")
    assert draft.choose(pk, judge.AiRunner()) == draft.DEFAULT_DRAFTER  # not codex: that would re-draft S1
