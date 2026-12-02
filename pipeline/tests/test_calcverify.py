"""calc-verify: calculation cards' answers are recomputed by their specs (synthetic cards only)."""

import pytest

from study_pipeline import calcverify
from study_pipeline.cli import main


def card(choices: list[str], answer: int, type_: str = "mcq") -> str:
    lines = "\n".join(f"- '{c}'" for c in choices)
    return f"---\nid: x\ntype: {type_}\nchoices:\n{lines}\nanswerIndex: {answer}\n---\n\n## 문제\n\n계산\n\n## 해설\n\n풀이\n"


def make(tmp_path, cid: str, md: str, spec: str):
    (tmp_path / "questions" / "t").mkdir(parents=True, exist_ok=True)
    (tmp_path / "calc").mkdir(exist_ok=True)
    (tmp_path / "questions" / "t" / f"{cid}.md").write_text(md)
    (tmp_path / "calc" / f"{cid}.py").write_text(spec)


@pytest.mark.parametrize("text,expected", [
    ("12.5%", (12.5, 0.05)), ("1,200억원", (1200.0, 0.5)), ("-3.25배", (-3.25, 0.005)), ("없음", None),
])
def test_parse_choice(text, expected):
    assert calcverify.parse_choice(text) == expected


def test_correct_answer_within_display_rounding(tmp_path):
    # ROE = 120 / 960 = 12.5%
    make(tmp_path, "c1", card(["10.0%", "12.5%", "15.0%", "8.3%", "20.0%"], 1), "def solve():\n    return 120 / 960 * 100\n")
    assert calcverify.verify(tmp_path) == ([], 1)


def test_wrong_answer_index_is_an_error(tmp_path):
    make(tmp_path, "c1", card(["10.0%", "12.5%", "15.0%"], 0), "def solve():\n    return 12.5\n")
    errors, _ = calcverify.verify(tmp_path)
    assert any("!= solve()" in e for e in errors)


def test_two_choices_matching_is_an_error(tmp_path):
    make(tmp_path, "c1", card(["12.5%", "12.50%", "15%"], 1), "def solve():\n    return 12.5\n")
    errors, _ = calcverify.verify(tmp_path)
    assert any("also matches" in e for e in errors)


def test_explicit_tolerance(tmp_path):
    make(tmp_path, "c1", card(["900", "1,040", "1,200"], 1), "TOLERANCE = 50\ndef solve():\n    return 1037.4\n")
    assert calcverify.verify(tmp_path)[0] == []


@pytest.mark.parametrize("spec,needle", [
    ("def solve():\n    raise ValueError('boom')\n", "boom"),
    ("x = 1\n", "KeyError"),
])
def test_broken_spec_is_an_error(tmp_path, spec, needle):
    make(tmp_path, "c1", card(["1", "2"], 0), spec)
    errors, _ = calcverify.verify(tmp_path)
    assert len(errors) == 1 and needle in errors[0]


def test_spec_without_card_and_non_mcq(tmp_path):
    make(tmp_path, "c1", card(["1", "2"], 0, type_="concept"), "def solve():\n    return 1\n")
    (tmp_path / "calc" / "orphan.py").write_text("def solve():\n    return 1\n")
    errors, n = calcverify.verify(tmp_path)
    assert n == 2
    assert any("orphan.py: no card" in e for e in errors)
    assert any("mcq cards" in e for e in errors)


def test_spec_cannot_import_from_its_directory(tmp_path):
    # `python -I` keeps the spec's directory off sys.path: a planted module there is not importable.
    make(tmp_path, "c1", card(["1", "2"], 0), "import helper\ndef solve():\n    return 1\n")
    (tmp_path / "calc" / "helper.py").write_text("")
    errors, _ = calcverify.verify(tmp_path)
    assert any("ModuleNotFoundError" in e for e in errors)


def test_missing_root_checks_nothing(tmp_path):
    assert calcverify.verify(tmp_path / "absent") == ([], 0)


def test_cli(tmp_path, capsys):
    make(tmp_path, "c1", card(["12.5%", "15%"], 0), "def solve():\n    return 12.5\n")
    assert main(["calc-verify", "--root", str(tmp_path)]) == 0
    assert "1 specs, 0 errors" in capsys.readouterr().out
