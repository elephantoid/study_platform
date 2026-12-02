"""Check the answers of calculation cards by running their solution specs (docs/EXAMS_FINANCE.md §8).

A calculation card is an `mcq` card under `<root>/questions/`. Its spec is `<root>/calc/<cardId>.py`
and defines `solve()`, which recomputes the answer from the numbers printed in the card. The value
must be in the unit the choices print (12.5 for "12.5%", 1200 for "1,200억원").

The correct choice must equal `solve()` up to its own display rounding (half a unit of its last
printed digit, or `TOLERANCE` when the spec sets one), and no other choice may fall inside that
band. Specs are code; they run in a separate isolated interpreter (`python -I`) with a timeout, so a
spec cannot import from the working tree or hang the check.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

from .check import split_front

_NUM = re.compile(r"-?\d[\d,]*(?:\.(\d+))?")
_RUNNER = (
    "import json, runpy, sys\n"
    "ns = runpy.run_path(sys.argv[1])\n"
    "print(json.dumps({'value': float(ns['solve']()), 'tolerance': ns.get('TOLERANCE')}))\n"
)
TIMEOUT_SEC = 10


def parse_choice(text: str) -> tuple[float, float] | None:
    """First number in a choice and half a unit of its last printed digit: "1,234.5억원" -> (1234.5, 0.05)."""
    m = _NUM.search(text)
    if not m:
        return None
    decimals = len(m.group(1) or "")
    return float(m.group(0).replace(",", "")), 0.5 * 10 ** -decimals


def run_spec(spec: Path) -> tuple[float, float | None]:
    out = subprocess.run(
        [sys.executable, "-I", "-c", _RUNNER, str(spec)],
        capture_output=True, text=True, timeout=TIMEOUT_SEC, cwd=spec.parent, check=False,
    )
    if out.returncode != 0:
        raise RuntimeError(out.stderr.strip().splitlines()[-1] if out.stderr.strip() else f"exit {out.returncode}")
    r = json.loads(out.stdout.strip().splitlines()[-1])
    return r["value"], r["tolerance"]


def check_card(front: dict, value: float, tolerance: float | None = None) -> list[str]:
    """Errors for one card given the recomputed answer."""
    if front.get("type") != "mcq":
        return [f"type is {front.get('type')!r}, calculation specs are for mcq cards"]
    choices, ai = front.get("choices") or [], front.get("answerIndex")
    if not isinstance(ai, int) or not 0 <= ai < len(choices):
        return ["answerIndex is missing or out of range"]
    parsed = [parse_choice(str(c)) for c in choices]
    if parsed[ai] is None:
        return [f"correct choice {choices[ai]!r} has no number"]
    shown, rounding = parsed[ai]
    band = rounding if tolerance is None else float(tolerance)
    errs = []
    if abs(shown - value) > band + 1e-9:
        errs.append(f"correct choice {choices[ai]!r} != solve() = {value:g} (allowed ±{band:g})")
    for i, p in enumerate(parsed):
        if i != ai and p is not None and abs(p[0] - value) <= band + 1e-9:
            errs.append(f"choice {i} {choices[i]!r} also matches solve() = {value:g}")
    return errs


def verify(root: Path) -> tuple[list[str], int]:
    """(errors, specs checked) for every `<root>/calc/*.py`. A missing root or calc/ dir checks nothing."""
    calc = root / "calc"
    if not calc.is_dir():
        return [], 0
    cards = {p.stem: p for p in (root / "questions").rglob("*.md")} if (root / "questions").is_dir() else {}
    errors, n = [], 0
    for spec in sorted(calc.glob("*.py")):
        n += 1
        rel = f"calc/{spec.name}"
        card = cards.get(spec.stem)
        if card is None:
            errors.append(f"{rel}: no card {spec.stem}.md under questions/")
            continue
        try:
            front, _ = split_front(card.read_text())
            value, tol = run_spec(spec)
        except (ValueError, RuntimeError, KeyError, json.JSONDecodeError, subprocess.TimeoutExpired) as e:
            errors.append(f"{rel}: {type(e).__name__}: {e}")
            continue
        errors += [f"{rel}: {m}" for m in check_card(front, value, tol)]
    return errors, n
