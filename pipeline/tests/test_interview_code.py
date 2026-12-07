"""Runs the Python code printed on self-written interview cards (sourceId: interview-original).

Same rule as test_card_code.py: each block is pinned by hash so the pre-commit hook never executes
code nobody has read. After a change, read the new block and update its pin by hand.
"""

import contextlib
import hashlib
import io
import math
import random
import re

from study_pipeline.config import CONTENT

PINS = {
    "ml-systems/io-mlsd-c04": ["920db6244c137840bc718231b1f6148c680826d959b13407f30197c21e809349"],
}


def blocks(card: str) -> list[str]:
    text = (CONTENT / "questions" / f"{card}.md").read_text()
    found = re.findall(r"```python\n(.*?)```", text, re.S)
    hashes = [hashlib.sha256(b.encode()).hexdigest() for b in found]
    assert hashes == PINS[card], f"{card}: code changed; read it, then update PINS: {hashes}"
    return found


def run(card: str, i: int = 0) -> tuple[dict, str]:
    ns: dict = {}
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        exec(compile(blocks(card)[i], card, "exec"), ns)
    return ns, out.getvalue()


def test_psi_card_prints_what_its_explanation_says():
    _, out = run("ml-systems/io-mlsd-c04")
    assert out.split() == ["0.0", "0.234"]
    # The explanation compares this with the symmetric KL of two unit-variance normals, delta^2 = 0.25.
    assert 0.2 < float(out.split()[1]) < 0.25


def test_psi_properties():
    psi = run("ml-systems/io-mlsd-c04")[0]["psi"]
    rng = random.Random(3)
    base = [rng.gauss(0, 1) for _ in range(20_000)]
    assert psi(base, base) == 0
    shifts = [psi(base, [rng.gauss(d, 1) for _ in range(20_000)]) for d in (0.1, 0.3, 0.6, 1.0)]
    assert shifts == sorted(shifts)  # a larger shift never scores lower
    # An empty bin on one side stays finite thanks to eps.
    assert math.isfinite(psi(base, [10.0] * 100))
