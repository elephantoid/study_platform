"""정보처리기사 문항 은행 수용 검사 (`ingest eip-bank`, study_pipeline/eip_bank.py).

- 실제 content/ 가 수용 기준(세세항목 ≥1, 세부항목 ≥3, 과목 ≥60, 전체 ≥300, 모든 mcq 근거)을 넘는다.
- 검사기 자체가 0문항 세세항목·숨김·보류·근거 없음을 제대로 잡는다(합성 카드).
- docs/EIP_COVERAGE.md 가 현재 은행과 같다(손으로 고치거나 갱신을 잊으면 실패).
결정적이다: 정렬된 파일 목록만 읽고 난수를 쓰지 않는다.
"""

import json
import re

import yaml

from study_pipeline import eip_bank
from study_pipeline.check import split_front
from study_pipeline.config import CONTENT, ROOT

STD = "eip-w-2027"


def test_real_bank_meets_acceptance():
    rep = eip_bank.build(STD)
    assert rep.ok, rep.failures
    th = eip_bank.Thresholds()
    assert rep.total_mcq >= th.total
    assert all(s["mcq"] >= th.per_subject for s in rep.subjects)
    assert all(d["mcq"] >= th.per_detail for d in rep.details)
    assert all(x["mcq"] >= 1 for d in rep.details for x in d["subs"])
    assert len(rep.subjects) == 4 and len(rep.details) == 53
    assert sum(len(d["subs"]) for d in rep.details) == 174


def test_coverage_doc_is_current():
    doc = (ROOT / "docs" / "EIP_COVERAGE.md").read_text()
    assert doc == eip_bank.to_markdown(eip_bank.build(STD)), "run: cd pipeline && uv run ingest eip-bank --write"


def test_held_ids_are_real_cards_and_not_counted():
    held = eip_bank.held_ids(STD)
    ids = {c["id"] for c in eip_bank.track_cards(STD)}
    assert set(held) <= ids, set(held) - ids
    assert set(eip_bank.build(STD).held) == set(held)


def test_basis_map_covers_every_detail():
    rep = eip_bank.build(STD)
    basis = eip_bank.basis_map(STD)
    assert {d["ref"] for d in rep.details} == set(basis)
    assert all(refs and all(r.strip() for r in refs) for refs in basis.values())


def _write_card(root, cid, refs, typ="mcq", **extra):
    d = root / "questions" / "eip-w-x"
    d.mkdir(parents=True, exist_ok=True)
    fm = {"id": cid, "type": typ, "examStandards": [STD], "syllabusRefs": refs, **extra}
    (d / f"{cid}.md").write_text("---\n" + yaml.safe_dump(fm, allow_unicode=True) + "---\n\n## 문제\n\nx\n")


def test_detects_gaps_hidden_held_and_missing_basis(tmp_path):
    content, eip = tmp_path / "content", tmp_path / "eip"
    eip.mkdir()
    _write_card(content, "a", ["1.1.1.1"])
    _write_card(content, "b", ["1.1.1.2"], hidden={"reason": "x", "decidedBy": "human", "date": "2026-12-31"})
    _write_card(content, "c", ["1.1.1.3"])
    _write_card(content, "d", ["1.1.2.1"], basis=[{"kind": "other", "ref": "card-level"}])
    (eip / f"held-{STD}.json").write_text(json.dumps({"items": [{"id": "c", "reason": "uncertain"}]}))
    (eip / f"basis-{STD}.json").write_text(json.dumps({"details": {"1.1.1": {"refs": ["ISO"]}}}))
    rep = eip_bank.build(STD, content=content, eip_dir=eip)
    assert rep.total_mcq == 2 and rep.hidden == ["b"] and rep.held == ["c"]
    assert rep.no_basis == []  # a 는 세부항목 근거, d 는 카드 근거
    fails = "\n".join(rep.failures)
    assert "세세항목 1.1.1.2" in fails and "세세항목 1.1.1.3" in fails  # 숨김·보류는 세지 않는다
    assert "세세항목 1.1.1.1" not in fails
    assert "전체 mcq 2 < 300" in fails and "1과목" in fails
    assert "세부항목 1.1.2 분석모델 확인: 근거(basis) 맵에 없음" in fails
    # 세부항목 근거도 카드 근거도 없으면 그 카드가 실패한다
    _write_card(content, "e", ["1.1.2.2"])
    assert "e" in eip_bank.build(STD, content=content, eip_dir=eip).no_basis


_ANS = re.compile(r"정답:\s*([①②③④])")


def test_every_counted_mcq_explains_each_choice():
    """과제 A: 문항마다 정답 해설과 오답 선지별 이유. 해설에 ①~④ 줄이 모두 있고 정답 줄이 answerIndex 다."""
    held = eip_bank.held_ids(STD)
    bad = []
    for path in sorted((CONTENT / "questions").rglob("*.md")):
        front, body = split_front(path.read_text())
        if STD not in (front.get("examStandards") or []) or front["type"] != "mcq" or front["id"] in held:
            continue
        ex = body.split("## 해설", 1)[1] if "## 해설" in body else ""
        lines = {m: re.search(rf"^\s*-\s*{m}\s*\S", ex, re.M) for m in "①②③④"[: len(front["choices"])]}
        m = _ANS.search(ex)
        if not all(lines.values()) or not m or "①②③④".index(m.group(1)) != front["answerIndex"]:
            bad.append(front["id"])
    assert not bad, bad
