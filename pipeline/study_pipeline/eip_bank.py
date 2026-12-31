"""정보처리기사 필기 문항 은행 수용 검사 (`ingest eip-bank`).

출제기준 manifest(`pipeline/manifests/exams/eip-w-2027.json`)의 세세항목·세부항목·과목마다 4지선다(mcq)
수를 세고, 은행 수용 기준을 못 넘으면 0 이 아닌 값으로 끝난다(CI·pre-commit 에서 쓸 수 있게).

세는 대상: 공개 `content/questions/` 의 시험 트랙 mcq 중 `hidden` 이 아니고 보류 목록
(`pipeline/manifests/eip/held-<standard>.json`, 정답 근거가 불확실해 수용 수치에서 뺀 문항)에 없는 것.
비공개 오버레이의 기출 카드(#89)는 세지 않는다. 자작 은행만으로 기준을 넘어야 한다.

출처 근거: 카드 frontmatter `basis` 가 있으면 그것, 없으면 카드가 걸린 세부항목의 근거
(`pipeline/manifests/eip/basis-<standard>.json`). 근거가 없는 mcq 가 하나라도 있으면 실패한다.

결정적이다: 파일 목록을 정렬해서 읽고, 난수를 쓰지 않는다.
"""

from __future__ import annotations

import json
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path

from .check import exam_manifests, split_front
from .config import CONTENT, MANIFEST_DIR

EIP_DIR = MANIFEST_DIR / "eip"


@dataclass(frozen=True)
class Thresholds:
    """은행 수용 기준 (2단계 과제 A). 세세항목 0문항은 언제나 실패다."""

    per_sub: int = 1
    per_detail: int = 3
    per_subject: int = 60
    total: int = 300


@dataclass
class BankReport:
    standard: str
    subjects: list[dict] = field(default_factory=list)  # {no, name, mcq, concept}
    details: list[dict] = field(default_factory=list)  # {ref, subject, item, name, mcq, subs:[{ref,name,mcq,concept}]}
    total_mcq: int = 0
    hidden: list[str] = field(default_factory=list)
    held: list[str] = field(default_factory=list)
    no_basis: list[str] = field(default_factory=list)
    failures: list[str] = field(default_factory=list)

    @property
    def ok(self) -> bool:
        return not self.failures


def load_json(path: Path, default):
    return json.loads(path.read_text()) if path.exists() else default


def held_ids(standard: str, eip_dir: Path = EIP_DIR) -> dict[str, str]:
    """보류 목록 {id: 사유}. 형식: {"standard":..., "items":[{"id","reason"}]}."""
    d = load_json(eip_dir / f"held-{standard}.json", {"items": []})
    return {i["id"]: i["reason"] for i in d.get("items", [])}


def basis_map(standard: str, eip_dir: Path = EIP_DIR) -> dict[str, list[str]]:
    d = load_json(eip_dir / f"basis-{standard}.json", {"details": {}})
    return {k: v.get("refs", []) for k, v in d.get("details", {}).items() if v.get("refs")}


def track_cards(standard: str, content: Path = CONTENT) -> list[dict]:
    """시험 트랙 카드 frontmatter (examStandards 에 standard 가 있는 것), 파일 경로 순."""
    out = []
    for path in sorted((content / "questions").rglob("*.md")):
        try:
            front = split_front(path.read_text())[0]
        except ValueError:
            continue
        if standard in (front.get("examStandards") or []):
            out.append(front)
    return out


def detail_of(ref: str) -> str:
    return ".".join(ref.split(".")[:3])


def build(standard: str = "eip-w-2027", content: Path = CONTENT, eip_dir: Path = EIP_DIR,
          th: Thresholds = Thresholds()) -> BankReport:
    manifest = exam_manifests()[standard]
    held = held_ids(standard, eip_dir)
    basis = basis_map(standard, eip_dir)
    rep = BankReport(standard)
    sub_mcq, sub_concept, det_mcq, subj_mcq, subj_concept = Counter(), Counter(), Counter(), Counter(), Counter()
    for c in track_cards(standard, content):
        cid, refs = c["id"], c.get("syllabusRefs") or []
        if c.get("hidden"):
            rep.hidden.append(cid)
            continue
        if cid in held:
            rep.held.append(cid)
            continue
        subj = refs[0].split(".")[0] if refs else "?"
        if c["type"] == "concept":
            subj_concept[subj] += 1
            for r in refs:
                sub_concept[r] += 1
            continue
        if c["type"] != "mcq":
            continue
        rep.total_mcq += 1
        subj_mcq[subj] += 1  # 과목은 첫 세세항목으로 정한다(토픽 트리와 같다: 카드 topicId 는 한 주요항목)
        for r in refs:
            sub_mcq[r] += 1
        for d in sorted({detail_of(r) for r in refs}):
            det_mcq[d] += 1
        if not c.get("basis") and not any(detail_of(r) in basis for r in refs):
            rep.no_basis.append(cid)

    for s in manifest["subjects"]:
        sn = str(s["no"])
        rep.subjects.append({"no": s["no"], "name": s["name"], "mcq": subj_mcq[sn], "concept": subj_concept[sn]})
        if subj_mcq[sn] < th.per_subject:
            rep.failures.append(f"{sn}과목 {s['name']}: mcq {subj_mcq[sn]} < {th.per_subject}")
        for it in s["items"]:
            for d in it["details"]:
                dref = f"{s['no']}.{it['no']}.{d['no']}"
                subs = [{"ref": f"{dref}.{x['no']}", "name": x["name"], "mcq": sub_mcq[f"{dref}.{x['no']}"],
                         "concept": sub_concept[f"{dref}.{x['no']}"]} for x in d["subs"]]
                rep.details.append({"ref": dref, "subject": s["name"], "item": it["name"], "name": d["name"],
                                    "mcq": det_mcq[dref], "subs": subs})
                if det_mcq[dref] < th.per_detail:
                    rep.failures.append(f"세부항목 {dref} {d['name']}: mcq {det_mcq[dref]} < {th.per_detail}")
                rep.failures += [f"세세항목 {x['ref']} {x['name']}: mcq {x['mcq']} < {th.per_sub}"
                                 for x in subs if x["mcq"] < th.per_sub]
                if dref not in basis:
                    rep.failures.append(f"세부항목 {dref} {d['name']}: 근거(basis) 맵에 없음")
    if rep.total_mcq < th.total:
        rep.failures.append(f"전체 mcq {rep.total_mcq} < {th.total}")
    rep.failures += [f"{cid}: 출처 근거 없음 (카드 basis 도 세부항목 근거도 없음)" for cid in rep.no_basis]
    return rep


def to_markdown(rep: BankReport, th: Thresholds = Thresholds()) -> str:
    """커버리지 표 (docs/EIP_COVERAGE.md). 수치는 `ingest eip-bank --write` 가 다시 만든다."""
    zero_sub = [x for d in rep.details for x in d["subs"] if x["mcq"] == 0]
    low_det = [d for d in rep.details if d["mcq"] < th.per_detail]
    lines = [
        f"# 정보처리기사 필기 문항 은행 커버리지 ({rep.standard})",
        "",
        "`cd pipeline && uv run ingest eip-bank --write` 가 만든 파일이다. 손으로 고치지 않는다.",
        "",
        "- 출제기준: 한국산업인력공단 정보처리기사 출제기준(필기), 적용 기간 2027.1.1~2029.12.31 "
        "(Q-Net 종목 페이지 https://www.q-net.or.kr/crf005.do?id=crf00503&jmCd=1320). "
        "트리 정본 `pipeline/manifests/exams/eip-w-2027.json` (항목 명칭만, Q-Net 출제기준 원문과 대조 완료).",
        "- 시험 구조: 4과목 × 20문항 = 80문항, 120분. 합격: 매 과목 40점 이상, 전 과목 평균 60점 이상 "
        "(국가기술자격법 시행령 제20조 제2항).",
        f"- 수용 기준: 세세항목 ≥ {th.per_sub}, 세부항목 ≥ {th.per_detail}, 과목 ≥ {th.per_subject}, 전체 ≥ {th.total} (4지선다 기준). "
        "숨김(`hidden`)·보류(`pipeline/manifests/eip/held-eip-w-2027.json`) 문항은 세지 않는다.",
        "",
        f"**판정: {'통과' if rep.ok else '실패'}** · 4지선다 {rep.total_mcq} · 0문항 세세항목 {len(zero_sub)} · "
        f"기준 미달 세부항목 {len(low_det)} · 숨김 {len(rep.hidden)} · 보류 {len(rep.held)}",
        "",
        "## 과목별",
        "",
        "| 과목 | 4지선다 | 개념 카드 |",
        "|---|---:|---:|",
    ]
    lines += [f"| {s['no']}. {s['name']} | {s['mcq']} | {s['concept']} |" for s in rep.subjects]
    lines += [f"| **합계** | **{rep.total_mcq}** | **{sum(s['concept'] for s in rep.subjects)}** |", ""]
    lines += ["## 세부항목별 (괄호 안은 세세항목별 4지선다 수)", "", "| 번호 | 주요항목 | 세부항목 | 4지선다 | 세세항목 |", "|---|---|---|---:|---|"]
    for d in rep.details:
        subs = ", ".join(f"{x['name']}({x['mcq']})" for x in d["subs"])
        lines.append(f"| {d['ref']} | {d['item']} | {d['name']} | {d['mcq']} | {subs} |")
    lines += ["", "## 0문항 세세항목", ""]
    lines += [f"- {x['ref']} {x['name']}" for x in zero_sub] or ["없음"]
    lines += ["", "## 기준 미달", ""]
    lines += [f"- {f}" for f in rep.failures] or ["없음"]
    return "\n".join(lines) + "\n"


def run(standard: str = "eip-w-2027", write: Path | None = None) -> int:
    rep = build(standard)
    for s in rep.subjects:
        print(f"{s['no']}과목 {s['name']}: 4지선다 {s['mcq']}, 개념 {s['concept']}")
    low = [d for d in rep.details if d["mcq"] < Thresholds().per_detail]
    zero = [x for d in rep.details for x in d["subs"] if x["mcq"] == 0]
    print(f"전체 4지선다 {rep.total_mcq}, 세부항목 {len(rep.details)} (기준 미달 {len(low)}), 0문항 세세항목 {len(zero)}, "
          f"숨김 {len(rep.hidden)}, 보류 {len(rep.held)}")
    if write:
        write.write_text(to_markdown(rep))
        print(f"wrote {write}")
    for f in rep.failures:
        print(f"FAIL {f}")
    print("eip-bank: ok" if rep.ok else f"eip-bank: {len(rep.failures)} failures")
    return 0 if rep.ok else 1
