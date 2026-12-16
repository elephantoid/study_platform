"""SKCT 공개 카드의 정답을 코드로 다시 계산한다 (CONTRACT §3.6).

카드 초안을 쓴 모델의 검산과 별개로, 문제 본문의 숫자·조건에서 정답을 새로 구해 `answerIndex` 의 보기와 대조한다.
계산형은 '정답 보기 하나만 맞는 값'인지, 추리형은 '조건을 만족하는 경우가 하나뿐이고 그 경우의 답이 정답 보기'인지 본다.
새 계산·추리 카드는 같은 PR 에서 여기에 넣는다.
"""

import itertools
import math
import re
from fractions import Fraction

import pytest
import yaml

from study_pipeline.config import CONTENT

QDIR = CONTENT / "questions"


def card(cid: str) -> dict:
    p = QDIR / f"skct-{cid.split('-')[1]}" / f"{cid}.md"
    return yaml.safe_load(p.read_text().split("---")[1])


def number(choice: str) -> float:
    """'1,260 km' → 1260, '15.0%' → 15, '19/66' → 19/66."""
    if m := re.fullmatch(r"\s*(\d+)/(\d+)\s*", choice):
        return int(m[1]) / int(m[2])
    nums = re.findall(r"\d[\d,]*(?:\.\d+)?", choice)
    assert len(nums) == 1, choice
    return float(nums[0].replace(",", ""))


NUMERIC = {
    # 창의수리
    "skct-math-q01": 72 * 315 / (72 + 54),
    "skct-math-q02": (0.20 * 500 - 0.12 * 500) / (0.30 - 0.20),
    "skct-math-q03": float((1 - 4 * (Fraction(1, 12) + Fraction(1, 18))) / Fraction(1, 18)),
    "skct-math-q04": (24000 * 1.25 * 0.88 - 24000) / 24000 * 100,
    "skct-math-q05": math.comb(8, 3) - math.comb(6, 1),
    "skct-math-q06": (math.comb(5, 2) + math.comb(4, 2) + math.comb(3, 2)) / math.comb(12, 2),
    # 자료해석 (계산형)
    "skct-data-q01": (966 - 840) / 840 * 100,
    "skct-data-q02": 184 / (216 + 184 + 152 + 136 + 112) * 100,
    "skct-data-q03": 320 * 137.5 / 100,
    # 수열추리
    "skct-series-q01": 35 - 12,
    "skct-series-q02": 96 * 2 / 3,
    "skct-series-q03": 59 + (17 + 3),
    "skct-series-q04": 42 + 68,
    "skct-series-q05": 18 + 5,
    "skct-series-q06": 7 / (96 * 2),
}


@pytest.mark.parametrize("cid", sorted(NUMERIC))
def test_numeric_answer_is_the_only_matching_choice(cid):
    c = card(cid)
    hits = [i for i, ch in enumerate(c["choices"]) if math.isclose(number(ch), NUMERIC[cid], rel_tol=1e-3)]
    assert hits == [c["answerIndex"]], (cid, c["choices"], NUMERIC[cid])


def series_rules_fit_given_terms():
    """수열 문항의 규칙이 주어진 항 전부를 설명하는지 (빈칸 직전까지)."""
    assert [95 - 12 * i for i in range(6)] == [95, 83, 71, 59, 47, 35]
    assert [729 * Fraction(2, 3) ** i for i in range(6)] == [729, 486, 324, 216, 144, 96]
    a = [4]
    for d in (5, 8, 11, 14, 17):
        a.append(a[-1] + d)
    assert a == [4, 9, 17, 28, 42, 59]
    f = [6, 10]
    while len(f) < 6:
        f.append(f[-1] + f[-2])
    assert f == [6, 10, 16, 26, 42, 68]
    assert [8 + 5 * (i // 2) if i % 2 == 0 else 31 - 4 * (i // 2) for i in range(6)] == [8, 31, 13, 27, 18, 23]
    assert [(i + 1, 3 * 2**i) for i in range(6)] == [(1, 3), (2, 6), (3, 12), (4, 24), (5, 48), (6, 96)]
    return True


def test_series_rules_fit_given_terms():
    assert series_rules_fit_given_terms()


# 자료해석 '옳은/옳지 않은 설명': 보기 문장마다 표에서 참·거짓을 다시 계산한다.
STATEMENTS = {
    "skct-data-q04": ("옳은", [
        round((400 - 360) / 360 * 100, 1) == 12.5,
        (440 - 400) / 400 < (115 - 100) / 100,
        round(115 / 440 * 100, 1) == 25.0,
        127 / 484 > 0.30,
        round((484 - 360) / 360 * 100, 1) == 30.0,
    ]),
    "skct-data-q05": ("옳지 않은", [
        520 - 480 == 40,
        180 / 400 == 0.45,
        54 / 360 == 0.15,
        240 * 2 == 480,
        72 / 480 == 0.125,
    ]),
    "skct-data-q06": ("옳은", [
        10 / 500 == 0.02 and 500 == max(500, 420, 360, 300, 240),
        14 / 420 < 9 / 360,
        9 == 6,
        math.isclose(12 / 300 - 10 / 500, 0.03),
        round((10 + 14 + 9 + 12 + 6) / (500 + 420 + 360 + 300 + 240) * 100, 1) == 2.5,
    ]),
}


@pytest.mark.parametrize("cid", sorted(STATEMENTS))
def test_statement_answer(cid):
    want, truth = STATEMENTS[cid]
    c = card(cid)
    assert f"{want} 것은" in (QDIR / f"skct-data/{cid}.md").read_text()
    pick = [i for i, t in enumerate(truth) if t == (want == "옳은")]
    assert pick == [c["answerIndex"]], (cid, truth)


def _sets(n_universe: int = 3):
    """벤 다이어그램 모형: 원소 n 개에 대해 집합 R,S,T(또는 C,A,B, K,L,M)의 모든 배정."""
    subsets = [frozenset(s) for k in range(n_universe + 1) for s in itertools.combinations(range(n_universe), k)]
    return itertools.product(subsets, repeat=3)


def every(x, y):
    return x <= y


def no(x, y):
    return not (x & y)


def some(x, y):
    return bool(x & y)


def some_not(x, y):
    return bool(x - y)


def test_logic_q01_only_one_necessary_conclusion():
    choices = [lambda r, s, t: every(r, t), lambda r, s, t: some(t, s), lambda r, s, t: no(r, t),
               lambda r, s, t: every(t, r), lambda r, s, t: some(r, t)]
    models = [(r, s, t) for r, s, t in _sets() if every(r, s) and no(s, t)]
    necessary = [i for i, f in enumerate(choices) if all(f(*m) for m in models)]
    # 존재 가정(R·S·T 비어 있지 않음)을 해도 답이 바뀌지 않는다.
    models_ne = [m for m in models if all(m)]
    necessary_ne = [i for i, f in enumerate(choices) if all(f(*m) for m in models_ne)]
    assert necessary == necessary_ne == [card("skct-logic-q01")["answerIndex"]]


def test_logic_q02_only_one_sufficient_premise():
    # 순서: (K, L, M). 결론: 어떤 K도 M이 아니다.
    choices = [lambda k, l, m: every(m, l), lambda k, l, m: some_not(k, m), lambda k, l, m: some(l, m),
               lambda k, l, m: some(k, l), lambda k, l, m: no(l, m)]
    sufficient = [i for i, f in enumerate(choices)
                  if all(no(k, m) for k, l, m in _sets() if every(k, l) and f(k, l, m))]
    assert sufficient == [card("skct-logic-q02")["answerIndex"]]


def test_logic_q03_only_one_necessarily_false():
    # 순서: (C, A, B). 전제: 모든 C는 A, 모든 A는 B, C 는 비어 있지 않다.
    choices = [lambda c, a, b: every(c, b), lambda c, a, b: every(a, b), lambda c, a, b: some(b, c),
               lambda c, a, b: some_not(c, b), lambda c, a, b: every(b, a)]
    models = [(c, a, b) for c, a, b in _sets() if every(c, a) and every(a, b) and c]
    false_always = [i for i, f in enumerate(choices) if not any(f(*m) for m in models)]
    assert false_always == [card("skct-logic-q03")["answerIndex"]]


def test_logic_q04_seating():
    names = ["민서", "준호", "유진", "하늘"]
    sols = []
    for perm in itertools.permutations(names):
        pos = {n: i + 1 for i, n in enumerate(perm)}
        if (pos["하늘"] in (1, 4) and pos["민서"] + 1 == pos["준호"]
                and pos["유진"] > pos["준호"] and pos["민서"] != 2):
            sols.append(perm)
    assert len(sols) == 1
    # 조건 하나라도 빼면 답이 하나로 정해지지 않는다 (잉여 조건 없음)
    conds = [lambda p: p["하늘"] in (1, 4), lambda p: p["민서"] + 1 == p["준호"],
             lambda p: p["유진"] > p["준호"], lambda p: p["민서"] != 2]
    for skip in range(4):
        n = sum(all(f(dict(zip(perm, range(1, 5)))) for j, f in enumerate(conds) if j != skip)
                for perm in itertools.permutations(names))
        assert n > 1, skip
    c = card("skct-logic-q04")
    assert c["choices"][c["answerIndex"]] == sols[0][1]


def test_logic_q05_first_speaker():
    names = ["은채", "지호", "나린", "도윤", "서윤"]
    firsts = set()
    for perm in itertools.permutations(names):
        p = {n: i for i, n in enumerate(perm)}
        if p["은채"] < p["지호"] and p["나린"] + 1 == p["도윤"] and p["지호"] < p["서윤"] and p["은채"] < p["나린"]:
            firsts.add(perm[0])
    c = card("skct-logic-q05")
    assert firsts == {c["choices"][c["answerIndex"]]}


def test_logic_q06_truth_tellers():
    names = ["다은", "민호", "서진"]
    ok = [x for x in names if [x == "다은", x == "다은", x == "민호"].count(True) == 2]
    c = card("skct-logic-q06")
    assert ok == [c["choices"][c["answerIndex"]]]


def test_every_computable_mcq_is_checked():
    """계산·추리 영역의 mcq 가 이 파일에서 빠지지 않게."""
    checked = set(NUMERIC) | set(STATEMENTS) | {f"skct-logic-q0{i}" for i in range(1, 7)}
    on_disk = {p.stem for d in ("skct-data", "skct-math", "skct-series", "skct-logic")
               for p in (QDIR / d).glob("*.md") if yaml.safe_load(p.read_text().split("---")[1])["type"] == "mcq"}
    assert on_disk <= checked, sorted(on_disk - checked)
