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
    "rag-retrieval/io-rag-c02": ["6d9e4b5e6041f3debc9bc486b59a423dbf8f8a65251cff13496420c4a4d459e9"],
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


def test_rag_metric_card_prints_what_its_explanation_says():
    _, out = run("rag-retrieval/io-rag-c02")
    assert out.splitlines() == ["['d1', 'd3', 'd5', 'd7', 'd2', 'd9']", "0.5 1.0", "0.5 1.0"]


def test_rag_metrics_against_brute_force():
    ns = run("rag-retrieval/io-rag-c02")[0]
    recall, rr, rrf = ns["recall_at_k"], ns["reciprocal_rank"], ns["rrf"]
    rng = random.Random(4)
    docs = [f"d{i}" for i in range(12)]
    for _ in range(500):
        ranked = rng.sample(docs, rng.randint(1, 12))
        gold = set(rng.sample(docs, rng.randint(1, 4)))
        k = rng.randint(1, 12)
        assert recall(ranked, gold, k) == sum(d in gold for d in ranked[:k]) / len(gold)
        hits = [i for i, d in enumerate(ranked, 1) if d in gold]
        assert rr(ranked, gold) == (1 / hits[0] if hits else 0.0)
    assert recall(["d1"], set(), 1) is None  # unanswerable query: left out of the recall average
    # RRF: a document first in every list wins; the fused list holds each document once.
    a, b = rng.sample(docs, 6), rng.sample(docs, 6)
    b = [a[0]] + [d for d in b if d != a[0]]
    fused = rrf([a, b])
    assert fused[0] == a[0] and sorted(fused) == sorted(set(a) | set(b))
