"""Exam-track code and calculation questions are checked by running them.

- Every eip mcq whose `## 문제` holds a ```c or ```python block is compiled/run from the card file
  itself; its stdout must equal choices[answerIndex]. Any other fenced language fails (deny by
  default), so a code card cannot escape the check. Card code is content authored in this repo and
  runs in CI with the same trust as the tests themselves (10 s timeout, no secrets in the job).
- Calculation cards (page replacement, scheduling, subnetting, ...) are recomputed here.
"""

import re
import shutil
import subprocess
import sys
from collections import OrderedDict

import pytest

from study_pipeline import check
from study_pipeline.config import CONTENT

_FENCE = re.compile(r"```([^\n`]*)\n(.*?)```", re.S)
_ALIAS = {"c": "c", "python": "python", "py": "python", "python3": "python", "sql": "sql"}
RUNNABLE = {"c", "python"}  # sql blocks are run by test_eip_sql.py


def _cards() -> dict[str, tuple[dict, str]]:
    out = {}
    for path in sorted((CONTENT / "questions").rglob("eip-*.md")):
        front, body = check.split_front(path.read_text())
        if front.get("type") == "mcq":
            out[front["id"]] = (front, body.split("\n## 해설")[0])
    return out


def _fences(prompt: str) -> list[tuple[str, str]]:
    """Every fenced block as (normalised language, source). Unknown tags keep their raw text."""
    out = []
    for tag, src in _FENCE.findall(prompt):
        t = tag.strip().split()[0].lower() if tag.strip() else ""
        out.append((_ALIAS.get(t, t or "(no tag)"), src))
    return out


CARDS = _cards()
FENCES = {cid: _fences(p) for cid, (f, p) in CARDS.items()}
CODE_CARDS = {cid: [b for b in fs if b[0] in RUNNABLE] for cid, fs in FENCES.items()}
CODE_CARDS = {cid: bs[0] for cid, bs in CODE_CARDS.items() if bs}


def test_every_fenced_block_is_checkable():
    # Deny by default: a fenced block in an mcq prompt must be C/Python (run here) or SQL (test_eip_sql.py),
    # and a card has at most one runnable block, so nothing escapes the execution check.
    bad = {cid: [lang for lang, _ in fs if lang not in RUNNABLE | {"sql"}] for cid, fs in FENCES.items()}
    assert {k: v for k, v in bad.items() if v} == {}
    multi = [cid for cid, fs in FENCES.items() if sum(lang in RUNNABLE for lang, _ in fs) > 1]
    assert multi == []


def answer(cid: str) -> str:
    f, _ = CARDS[cid]
    return f["choices"][f["answerIndex"]]


@pytest.mark.parametrize("cid", sorted(CODE_CARDS))
def test_code_answer_matches_execution(cid, tmp_path):
    lang, src = CODE_CARDS[cid]
    if lang == "python":
        run = subprocess.run([sys.executable, "-I", "-c", src], capture_output=True, text=True, timeout=10)
    else:
        cc = shutil.which("cc") or shutil.which("gcc") or shutil.which("clang")
        assert cc is not None, "a C compiler is required to verify C answers (fail closed)"
        (tmp_path / "a.c").write_text(src)
        exe = tmp_path / "a.out"
        build = subprocess.run([cc, "-std=c11", "-Wall", "-Werror", "-o", str(exe), str(tmp_path / "a.c")],
                               capture_output=True, text=True, timeout=30)
        assert build.returncode == 0, build.stderr
        run = subprocess.run([str(exe)], capture_output=True, text=True, timeout=10)
    assert run.returncode == 0, run.stderr
    assert run.stdout.strip() == answer(cid), f"{cid}: ran {run.stdout!r}"


# ---------- calculation cards ----------

def page_faults(refs, frames, policy):
    mem: OrderedDict[int, None] = OrderedDict()
    faults = 0
    for p in refs:
        if p in mem:
            if policy == "LRU":
                mem.move_to_end(p)
            continue
        faults += 1
        if len(mem) == frames:
            mem.popitem(last=False)
        mem[p] = None
    return faults


def sjf_avg_wait(bursts):
    t, waits = 0, []
    for b in sorted(bursts):
        waits.append(t)
        t += b
    return sum(waits) / len(waits)


def best_fit(holes, size):
    fit = [h for h in holes if h >= size]
    return min(fit, key=lambda h: h - size)


def fmt(x):
    return str(int(x)) if float(x).is_integer() else str(x)


CALC = {
    "eip-pl-q036": lambda: fmt(page_faults([1, 2, 3, 4, 1, 2, 5, 1, 2, 3, 4, 5], 3, "FIFO")),
    "eip-pl-q037": lambda: fmt(page_faults([7, 0, 1, 2, 0, 3, 0, 4], 3, "LRU")),
    "eip-pl-q038": lambda: f"{best_fit([10, 4, 20, 18], 12)}KB",
    "eip-pl-q040": lambda: fmt(sjf_avg_wait([6, 8, 7, 3])),
    "eip-pl-q041": lambda: max({"A": (5, 20), "B": (40, 20), "C": (15, 45), "D": (20, 2)}.items(),
                               key=lambda kv: (kv[1][0] + kv[1][1]) / kv[1][1])[0],
    "eip-pl-q046": lambda: "chmod 754 file",
    "eip-pl-q047": lambda: fmt(6 * 5 // 2),
    "eip-pl-q051": lambda: fmt(2 ** (32 - 27) - 2),
}


def test_calculation_inventory():
    assert set(CALC) <= set(CARDS), f"calculation cards missing: {set(CALC) - set(CARDS)}"


@pytest.mark.parametrize("cid", sorted(CALC))
def test_calculation_answer(cid):
    assert CALC[cid]() == answer(cid)


def test_belady_example_is_real():
    # q036 해설 ④: 같은 참조열을 프레임 4개로 돌리면 부재가 더 많다(벨레이디 모순)
    refs = [1, 2, 3, 4, 1, 2, 5, 1, 2, 3, 4, 5]
    assert page_faults(refs, 4, "FIFO") == 10 > page_faults(refs, 3, "FIFO") == 9


def test_chmod_754_bits():
    assert int("754", 8) == 0o700 | 0o050 | 0o004


