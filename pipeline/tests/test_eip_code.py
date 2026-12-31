"""Exam-track code and calculation questions are checked by running them.

- Every eip mcq whose `## 문제` holds a ```c or ```python block is compiled/run from the card file
  itself; its stdout must equal choices[answerIndex]. Any other fenced language fails (deny by
  default), so a code card cannot escape the check. Card code is content authored in this repo and
  runs in CI with the same trust as the tests themselves (10 s timeout, no secrets in the job).
- Calculation cards (page replacement, scheduling, subnetting, ...) are recomputed here.
"""

import ipaddress
import re
import shutil
import subprocess
import sys
from collections import OrderedDict

import pytest

from study_pipeline import check
from study_pipeline.config import CONTENT

# Fences open and close at the start of a line; the info string must be exactly one known tag
# (no aliases, no extra words), so this file and test_eip_sql.py (```sql\n) see the same blocks.
_FENCE = re.compile(r"^```([^\n`]*)\n(.*?)^```", re.S | re.M)
LANGS = {"c", "python", "sql"}
RUNNABLE = {"c", "python"}  # sql blocks are run by test_eip_sql.py
DISPLAY = {"java", "bash"}  # illustration only: allowed outside an mcq prompt, never in one


def _cards() -> dict[str, tuple[dict, str, str]]:
    """Every eip card of any type, as id -> (front, prompt, whole body). Duplicate ids fail."""
    out: dict[str, tuple[dict, str, str]] = {}
    for path in sorted((CONTENT / "questions").rglob("eip-*.md")):
        front, body = check.split_front(path.read_text())
        cid = front.get("id") or str(path)
        assert cid not in out, f"duplicate card id {cid} ({path})"
        out[cid] = (front, body.split("\n## 해설")[0], body)
    return out


def _fences(text: str) -> list[tuple[str, str]]:
    """Every fenced block as (tag, source). A tag outside LANGS is reported as-is and fails the gate."""
    return [(tag if tag in LANGS | DISPLAY else f"(bad tag {tag!r})", src) for tag, src in _FENCE.findall(text)]


CARDS = _cards()
FENCES = {cid: _fences(body) for cid, (_, _, body) in CARDS.items()}
# Only an mcq prompt's block is executed, and only when the whole card passed the tag gate above.
CODE_CARDS = {
    cid: [b for b in _fences(prompt) if b[0] in RUNNABLE]
    for cid, (f, prompt, _) in CARDS.items()
    if f.get("type") == "mcq" and all(lang in LANGS | DISPLAY for lang, _ in FENCES[cid])
}
CODE_CARDS = {cid: bs[0] for cid, bs in CODE_CARDS.items() if bs}


def test_every_fenced_block_is_checkable():
    # Deny by default, on every eip card and its whole body: a fenced block must be exactly ```c,
    # ```python (run here) or ```sql (test_eip_sql.py); ```java/```bash only as illustrations outside
    # an mcq prompt. A runnable block may appear only in an mcq prompt, at most one per card, so no
    # code that decides an answer escapes the execution check.
    bad = {cid: [lang for lang, _ in fs if lang not in LANGS | DISPLAY] for cid, fs in FENCES.items()}
    for cid, (f, prompt, _) in CARDS.items():
        if f.get("type") == "mcq":  # add to, never replace, the card's list above
            bad[cid] += [lang for lang, _ in _fences(prompt) if lang in DISPLAY]
    assert {k: v for k, v in bad.items() if v} == {}
    multi = [cid for cid, (_, prompt, _) in CARDS.items() if sum(lang in RUNNABLE for lang, _ in _fences(prompt)) > 1]
    assert multi == []


def test_no_runnable_mcq_is_skipped():
    # Fail closed: every mcq whose prompt has a runnable block must be in CODE_CARDS (i.e. executed).
    want = {cid for cid, (f, prompt, _) in CARDS.items() if f.get("type") == "mcq" and any(lang in RUNNABLE for lang, _ in _fences(prompt))}
    assert want == set(CODE_CARDS)


def test_gate_rejects_bad_tags_in_an_mcq_prompt():
    # Regression for the earlier dict-merge bug: a bad tag and a display tag in one mcq both count.
    fs = _fences("```Python\nprint(1)\n```\n```java\nx\n```\n")
    assert [lang for lang, _ in fs] == ["(bad tag 'Python')", "java"]


def answer(cid: str) -> str:
    f = CARDS[cid][0]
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
    # 1과목 소프트웨어 개발
    "eip-sw-q025": lambda: "D 팬인 {}, C 팬아웃 {}".format(
        sum(1 for a, b in EDGES if b == "D"), sum(1 for a, b in EDGES if a == "C")),
    "eip-sw-q055": lambda: f"{36000 // 300 // 6}개월",
    "eip-sw-q058": lambda: f"{(2000 + 4 * 3500 + 8000) // 6:,}",
    "eip-sw-q067": lambda: fmt(11 - 9 + 2),
    # 출제 경향 자작 묶음 (2026-12-17)
    "eip-sw-q114": lambda: f"{30000 // (5 * 250)}개월",
    "eip-pl-q067": lambda: str(ipaddress.ip_network("192.168.5.77/26", strict=False).broadcast_address),
    # 은행 보강 (2026-12-31)
    "eip-sw-q120": lambda: fmt(8 * 7 // 2),
}

EDGES = [("A", "B"), ("A", "C"), ("B", "D"), ("C", "D"), ("C", "E"), ("E", "D")]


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


