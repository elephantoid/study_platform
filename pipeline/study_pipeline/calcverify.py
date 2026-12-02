"""Check the answers of calculation cards by recomputing them (docs/EXAMS_FINANCE.md §8.3).

A calculation card is an `mcq` card under `<root>/questions/`. Its spec is `<root>/calc/<cardId>.yaml`:

    vars:   {ni: 120, equity: 960}          # numbers printed in the card
    steps:  {roe: "ni / equity * 100"}      # evaluated in order; may use earlier names
    answer: roe
    tolerance: 0.05                         # optional, absolute

Specs are data, not code: every expression is parsed with `ast` and only arithmetic, names already
defined, number/list literals and the functions in `FUNCS` are evaluated. Nothing is imported or
executed. The answer is in the unit the choices print (12.5 for "12.5%", 1200 for "1,200억원").

Every choice must hold exactly one number. The correct one must equal the answer within its display
rounding (half a unit of its last printed digit) or the spec's tolerance (at most 1% of the value),
and no other choice may fall inside that band. Every mcq card under the root must say `calc: true`
or `calc: false` (so the check cannot be skipped by leaving it out), and `calc: true` needs a spec.
Intermediate values are bounded (|x| <= 1e18) and expressions to 200 nodes.
"""

import ast
import math
import operator
import re
from pathlib import Path

import yaml

from .check import split_front

MAX_TOLERANCE_RATIO = 0.01
MAX_EXPONENT = 1000
MAX_MAGNITUDE = 1e18   # every intermediate value; money in 원 fits with room to spare
MAX_NODES = 200        # per expression
_MINUS = str.maketrans({"−": "-", "‒": "-", "–": "-", "—": "-", "―": "-"})
_NUM = re.compile(r"(\()?(-)?(\d{1,3}(?:,\d{3})+|\d+)(?:\.(\d+))?(\))?")


def _npv(rate: float, flows: list) -> float:
    """flows[0] at t=0."""
    return sum(cf / (1 + rate) ** t for t, cf in enumerate(flows))


def _irr(flows: list) -> float:
    lo, hi = -0.99, 10.0
    f_lo = _npv(lo, flows)
    if f_lo * _npv(hi, flows) > 0:
        raise ValueError("irr: no sign change in [-0.99, 10]")
    for _ in range(200):
        mid = (lo + hi) / 2
        if (_npv(mid, flows) > 0) == (f_lo > 0):
            lo, f_lo = mid, _npv(mid, flows)
        else:
            hi = mid
    return (lo + hi) / 2


def _annuity(rate: float, n: float) -> float:
    """Present value of 1 per period for n periods."""
    return n if rate == 0 else (1 - (1 + rate) ** -n) / rate


FUNCS = {
    "abs": abs, "min": min, "max": max, "round": round, "sum": sum,
    "sqrt": math.sqrt, "ln": math.log, "log10": math.log10, "exp": math.exp,
    "npv": _npv, "irr": _irr, "annuity": _annuity,
}
_BIN = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv,
        ast.FloorDiv: operator.floordiv, ast.Mod: operator.mod, ast.Pow: operator.pow}
_UNARY = {ast.USub: operator.neg, ast.UAdd: operator.pos}


def evaluate(expr: str, env: dict[str, float]):
    """Arithmetic only. Raises ValueError for anything else."""
    def ev(n: ast.AST):
        match n:
            case ast.Expression(body=b):
                return ev(b)
            case ast.Constant(value=v) if isinstance(v, (int, float)) and not isinstance(v, bool):
                return v
            case ast.Name(id=name) if name in env:
                return env[name]
            case ast.BinOp(left=l, op=op, right=r) if type(op) in _BIN:
                a, b = ev(l), ev(r)
                if isinstance(op, ast.Pow):
                    if abs(b) > MAX_EXPONENT:
                        raise ValueError(f"exponent {b} too large")
                    a, b = float(a), float(b)  # float pow overflows instead of building a huge int
                return safe(_BIN[type(op)], a, b)
            case ast.UnaryOp(op=op, operand=x) if type(op) in _UNARY:
                return _UNARY[type(op)](ev(x))
            case ast.List(elts=e) | ast.Tuple(elts=e):
                return [ev(x) for x in e]
            case ast.Call(func=ast.Name(id=f), args=args, keywords=[]) if f in FUNCS:
                return safe(FUNCS[f], *[ev(a) for a in args])
        raise ValueError(f"not allowed in a calc spec: {ast.unparse(n) if not isinstance(n, ast.Expression) else expr}")
    def bounded(v):
        for x in v if isinstance(v, list) else [v]:
            if isinstance(x, (int, float)) and not (math.isfinite(x) and abs(x) <= MAX_MAGNITUDE):
                raise ValueError(f"intermediate value out of range in {expr!r}")
        return v
    def safe(f, *a):
        try:
            return bounded(f(*a))
        except OverflowError as e:
            raise ValueError(f"overflow in {expr!r}") from e
    try:
        tree = ast.parse(str(expr), mode="eval")
    except SyntaxError as e:
        raise ValueError(f"syntax error in {expr!r}") from e
    if sum(1 for _ in ast.walk(tree)) > MAX_NODES:
        raise ValueError(f"expression longer than {MAX_NODES} nodes")
    return ev(tree)


def solve(spec: dict) -> tuple[float, float | None]:
    """(answer, tolerance) of a parsed spec."""
    if not isinstance(spec, dict) or set(spec) - {"vars", "steps", "answer", "tolerance"}:
        raise ValueError("spec keys are vars, steps, answer, tolerance")
    env: dict[str, float] = {}
    for name, v in (spec.get("vars") or {}).items():
        if not isinstance(v, (int, float)) or isinstance(v, bool):
            raise ValueError(f"var {name} must be a number")
        env[str(name)] = v
    for name, expr in (spec.get("steps") or {}).items():
        if name in env or name in FUNCS:
            raise ValueError(f"step {name} redefines a name")
        env[str(name)] = evaluate(expr, env)
    value = evaluate(str(spec.get("answer", "")), env)
    if not isinstance(value, (int, float)) or not math.isfinite(value):
        raise ValueError(f"answer is not a finite number: {value!r}")
    tol = spec.get("tolerance")
    if tol is not None and (not isinstance(tol, (int, float)) or not math.isfinite(tol) or tol <= 0):
        raise ValueError("tolerance must be a positive number")
    return float(value), tol


def parse_choice(text: str) -> tuple[float, float] | None:
    """The single number of a choice and half a unit of its last printed digit, or None.

    "1,234.5억원" -> (1234.5, 0.05); "(1,200)" and "−3" are negative; zero or several numbers -> None.
    """
    found = list(_NUM.finditer(str(text).translate(_MINUS)))
    if len(found) != 1:
        return None
    paren_open, minus, whole, frac, paren_close = found[0].groups()
    value = float(whole.replace(",", "") + (f".{frac}" if frac else ""))
    if minus or (paren_open and paren_close):
        value = -value
    return value, 0.5 * 10 ** -len(frac or "")


def check_card(front: dict, value: float, tolerance: float | None = None) -> list[str]:
    """Errors for one card given the recomputed answer."""
    if front.get("type") != "mcq":
        return [f"type is {front.get('type')!r}, calculation specs are for mcq cards"]
    choices, ai = front.get("choices") or [], front.get("answerIndex")
    if not isinstance(ai, int) or not 0 <= ai < len(choices):
        return ["answerIndex is missing or out of range"]
    parsed = [parse_choice(c) for c in choices]
    if unparsed := [i for i, p in enumerate(parsed) if p is None]:
        # A distractor without one clear number could hide a second correct answer.
        return [f"choice {i} {choices[i]!r} must hold exactly one number" for i in unparsed]
    shown, rounding = parsed[ai]
    band = rounding
    if tolerance is not None:
        if tolerance > max(rounding, MAX_TOLERANCE_RATIO * abs(shown)):
            return [f"tolerance {tolerance:g} is wider than 1% of {shown:g}"]
        band = max(rounding, float(tolerance))
    errs = []
    if abs(shown - value) > band + 1e-9:
        errs.append(f"correct choice {choices[ai]!r} != answer {value:g} (allowed ±{band:g})")
    for i, p in enumerate(parsed):
        if i != ai and p is not None and abs(p[0] - value) <= band + 1e-9:
            errs.append(f"choice {i} {choices[i]!r} also matches answer {value:g}")
    return errs


def verify(root: Path) -> tuple[list[str], int]:
    """(errors, specs checked) for `<root>`. Cards with `calc: true` need a spec; every spec needs its card."""
    qdir, cdir = root / "questions", root / "calc"
    cards = {p.stem: p for p in qdir.rglob("*.md")} if qdir.is_dir() else {}
    specs = {p.stem: p for p in cdir.glob("*.yaml")} if cdir.is_dir() else {}
    errors = [f"calc/{p.name}: specs are YAML (calc/<cardId>.yaml), not code"
              for p in (cdir.iterdir() if cdir.is_dir() else []) if p.suffix != ".yaml"]
    fronts = {}
    for cid, path in cards.items():
        try:
            fronts[cid] = split_front(path.read_text())[0]
        except ValueError as e:
            if cid in specs:
                errors.append(f"{path.relative_to(root)}: {e}")
            continue
        if fronts[cid].get("type") == "mcq" and not isinstance(fronts[cid].get("calc"), bool):
            errors.append(f"{path.relative_to(root)}: mcq card must say calc: true or calc: false")
        if fronts[cid].get("calc") is True and cid not in specs:
            errors.append(f"{path.relative_to(root)}: calc: true but no calc/{cid}.yaml")
    for cid, spec in sorted(specs.items()):
        rel = f"calc/{spec.name}"
        if cid not in cards:
            errors.append(f"{rel}: no card {cid}.md under questions/")
            continue
        if cid not in fronts:
            continue
        try:
            value, tol = solve(yaml.safe_load(spec.read_text()))
        except (ValueError, TypeError, ZeroDivisionError, OverflowError, yaml.YAMLError) as e:
            errors.append(f"{rel}: {type(e).__name__}: {e}")
            continue
        errors += [f"{rel}: {m}" for m in check_card(fronts[cid], value, tol)]
    return errors, len(specs)
