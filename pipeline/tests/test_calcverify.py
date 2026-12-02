"""calc-verify: calculation cards' answers are recomputed from YAML specs (synthetic cards only)."""

import pytest

from study_pipeline import calcverify
from study_pipeline.cli import main


def card(choices: list[str], answer: int, type_: str = "mcq", extra: str = "calc: true\n") -> str:
    lines = "\n".join(f"- '{c}'" for c in choices)
    return f"---\nid: x\ntype: {type_}\n{extra}choices:\n{lines}\nanswerIndex: {answer}\n---\n\n## 문제\n\n계산\n\n## 해설\n\n풀이\n"


def make(tmp_path, cid: str, md: str | None, spec: str | None):
    (tmp_path / "questions" / "t").mkdir(parents=True, exist_ok=True)
    (tmp_path / "calc").mkdir(exist_ok=True)
    if md is not None:
        (tmp_path / "questions" / "t" / f"{cid}.md").write_text(md)
    if spec is not None:
        (tmp_path / "calc" / f"{cid}.yaml").write_text(spec)


ROE = "vars: {ni: 120, equity: 960}\nsteps: {roe: ni / equity * 100}\nanswer: roe\n"


@pytest.mark.parametrize("text,expected", [
    ("12.5%", (12.5, 0.05)), ("1,200억원", (1200.0, 0.5)), ("-3.25배", (-3.25, 0.005)),
    ("−3.25배", (-3.25, 0.005)), ("(1,200)", (-1200.0, 0.5)),
    ("없음", None), ("3년 후 120", None), ("1,20", None),
])
def test_parse_choice(text, expected):
    assert calcverify.parse_choice(text) == expected


def test_correct_answer_within_display_rounding(tmp_path):
    make(tmp_path, "c1", card(["10.0%", "12.5%", "15.0%", "8.3%", "20.0%"], 1), ROE)
    assert calcverify.verify(tmp_path) == ([], 1)


def test_wrong_answer_index_is_an_error(tmp_path):
    make(tmp_path, "c1", card(["10.0%", "12.5%", "15.0%"], 0), ROE)
    errors, _ = calcverify.verify(tmp_path)
    assert any("!= answer 12.5" in e for e in errors)


def test_two_choices_matching_is_an_error(tmp_path):
    make(tmp_path, "c1", card(["12.5%", "12.50%", "15%"], 1), ROE)
    assert any("also matches" in e for e in calcverify.verify(tmp_path)[0])


def test_tolerance_is_bounded(tmp_path):
    make(tmp_path, "c1", card(["900", "1,040", "1,200"], 1), "vars: {x: 1037.4}\nanswer: x\ntolerance: 5\n")
    assert calcverify.verify(tmp_path)[0] == []
    make(tmp_path, "c1", None, "vars: {x: 1037.4}\nanswer: x\ntolerance: 500\n")
    assert any("wider than 1%" in e for e in calcverify.verify(tmp_path)[0])


def test_finance_helpers():
    env: dict = {}
    assert calcverify.evaluate("npv(0.1, [-100, 110])", env) == pytest.approx(0)
    assert calcverify.evaluate("irr([-100, 110])", env) == pytest.approx(0.1, abs=1e-9)
    assert calcverify.evaluate("annuity(0.05, 3)", env) == pytest.approx(1 / 1.05 + 1 / 1.05**2 + 1 / 1.05**3)


@pytest.mark.parametrize("expr", [
    "__import__('os').system('true')", "open('x')", "(1).__class__", "x", "lambda: 1",
    "[i for i in range(3)]", "2 ** 100000", "'a' * 3", "sum.__doc__",
    "999 ** 999", "10 ** 9 * 10 ** 9 * 10 ** 9", "+".join(["1"] * 150),
])
def test_anything_but_arithmetic_is_refused(expr):
    with pytest.raises(ValueError):
        calcverify.evaluate(expr, {})


@pytest.mark.parametrize("spec,needle", [
    ("vars: {a: 1}\nanswer: a / 0\n", "ZeroDivisionError"),
    ("vars: {a: '1'}\nanswer: a\n", "must be a number"),
    ("vars: {a: 1}\nsteps: {a: a + 1}\nanswer: a\n", "redefines"),
    ("vars: {a: 1}\nanswer: a\nextra: 1\n", "spec keys"),
    ("vars: {a: 1}\nanswer: a\ntolerance: .nan\n", "positive number"),
    ("vars: {a: 1}\nanswer: exp(1000)\n", "overflow"),
])
def test_broken_spec_is_an_error(tmp_path, spec, needle):
    make(tmp_path, "c1", card(["1", "2"], 0), spec)
    errors, _ = calcverify.verify(tmp_path)
    assert len(errors) == 1 and needle in errors[0], errors


def test_distractor_without_a_number_is_an_error(tmp_path):
    make(tmp_path, "c1", card(["12.5%", "답 없음", "15%"], 0), ROE)
    assert any("choice 1 '답 없음' must hold exactly one number" in e for e in calcverify.verify(tmp_path)[0])


def test_mcq_must_declare_calc(tmp_path):
    make(tmp_path, "c1", card(["1", "2"], 0, extra=""), None)
    make(tmp_path, "c2", card(["1", "2"], 0, extra="calc: false\n"), None)
    errors, _ = calcverify.verify(tmp_path)
    assert errors == ["questions/t/c1.md: mcq card must say calc: true or calc: false"]


def test_coverage_both_ways(tmp_path):
    make(tmp_path, "c1", card(["1", "2"], 0), None)  # calc: true, no spec
    make(tmp_path, "orphan", None, "vars: {a: 1}\nanswer: a\n")                # spec, no card
    make(tmp_path, "c2", card(["1", "2"], 0, type_="concept"), "vars: {a: 1}\nanswer: a\n")
    (tmp_path / "calc" / "c3.py").write_text("print(1)\n")
    errors, n = calcverify.verify(tmp_path)
    assert n == 2
    assert any("calc: true but no calc/c1.yaml" in e for e in errors)
    assert any("orphan.yaml: no card" in e for e in errors)
    assert any("mcq cards" in e for e in errors)
    assert any("c3.py: specs are YAML" in e for e in errors)


def test_missing_root_checks_nothing(tmp_path):
    assert calcverify.verify(tmp_path / "absent") == ([], 0)


def test_cli(tmp_path, capsys):
    make(tmp_path, "c1", card(["12.5%", "15%"], 0), ROE)
    assert main(["calc-verify", "--root", str(tmp_path)]) == 0
    assert "1 specs, 0 errors" in capsys.readouterr().out
