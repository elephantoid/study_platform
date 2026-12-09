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
    "rag-retrieval/io-rag-c02": ["ae08796c7c93f82b7524fe3ad50a8bdbbf2869785fd5f84b4fcd04457966d76a"],
    "machine-learning/io-mlc-c01": ["320e790aa6bb6855dc09d44ef3c34e26d7808a9d8d6870656e4cc7fc4af3d24d"],
    "machine-learning/io-mlc-c02": ["c95a1cbe8ea1c5d170aa7a2ffa5b05ad267d3cdd784c6cd0b424a499f5c89465"],
    "machine-learning/io-mlc-c03": ["a85b0c4918db6fdc218c499900eeba4c0ed874ac25aa6abb4a60c4c5c1c5f4c8"],
    "deep-learning/io-mlc-c04": ["a31824baf6a57e42ba114457af9ca1e20314ebbbac19f45f244d9d92dacc6ebc"],
    "machine-learning/io-mlc-c05": ["369e25da0122cd1eb99bbb652e4dac7f84b09995a5afedfee8d170276d79f11b"],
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
    # Unanswerable query: left out of every retrieval average, recall and MRR alike.
    assert recall(["d1"], set(), 1) is None
    assert rr(["d1"], set()) is None
    # RRF: a document first in every list wins; the fused list holds each document once.
    a, b = rng.sample(docs, 6), rng.sample(docs, 6)
    b = [a[0]] + [d for d in b if d != a[0]]
    fused = rrf([a, b])
    assert fused[0] == a[0] and sorted(fused) == sorted(set(a) | set(b))


# --- ML coding cards (io-mlc-*): numpy implementations checked against independent references. ---


def test_softmax_ce_card_prints_what_its_explanation_says():
    _, out = run("machine-learning/io-mlc-c01")
    assert out.splitlines() == ["[[0.09  0.245 0.665]]", "0.4076"]


def test_softmax_ce_gradient_matches_finite_differences():
    import numpy as np

    ns = run("machine-learning/io-mlc-c01")[0]
    softmax, ce = ns["softmax"], ns["cross_entropy"]
    rng = np.random.default_rng(5)
    z, y = rng.normal(size=(4, 6)) * 3, rng.integers(0, 6, size=4)
    assert np.allclose(softmax(z).sum(-1), 1) and np.allclose(softmax(z), softmax(z + 1e4))
    _, g = ce(z, y)
    eps, num = 1e-6, np.zeros_like(z)
    for i in np.ndindex(z.shape):
        d = np.zeros_like(z)
        d[i] = eps
        num[i] = (ce(z + d, y)[0] - ce(z - d, y)[0]) / (2 * eps)
    assert np.allclose(g, num, atol=1e-6)
    # A true class 200 logits below the max: naive log(softmax) is -inf, the card's loss stays finite.
    loss, _ = ce(np.array([[0.0, 200.0]]), np.array([0]))
    assert abs(loss - 200.0) < 1e-9


def test_logreg_card_prints_what_its_explanation_says():
    _, out = run("machine-learning/io-mlc-c02")
    assert out.splitlines() == ["[ 3.13 -1.55] 0.68", "0.206 0.936"]


def test_logreg_reaches_the_regularized_optimum():
    import numpy as np

    ns = run("machine-learning/io-mlc-c02")[0]
    fit, log_sigmoid = ns["fit_logreg"], ns["log_sigmoid"]
    assert np.isfinite(log_sigmoid(np.array([-1000.0, 1000.0]))).all()
    rng = np.random.default_rng(6)
    X = rng.normal(size=(300, 3))
    y = (rng.random(300) < 1 / (1 + np.exp(-(X @ [1.0, -2.0, 0.5])))).astype(float)
    w, b = fit(X, y, lr=0.5, l2=1e-2, steps=5000)
    # At the optimum the gradient of the regularized loss is zero.
    p = 1 / (1 + np.exp(-(X @ w + b)))
    assert np.allclose(X.T @ (p - y) / len(y) + 1e-2 * w, 0, atol=1e-6)
    assert abs((p - y).mean()) < 1e-6


def test_kmeans_card_prints_what_its_explanation_says():
    _, out = run("machine-learning/io-mlc-c03")
    assert out.splitlines() == ["[[0.0, 0.0], [0.0, 5.0], [4.9, 5.0]]", "134.0"]


def test_kmeans_result_is_a_fixed_point():
    import numpy as np

    kmeans = run("machine-learning/io-mlc-c03")[0]["kmeans"]
    rng = np.random.default_rng(7)
    X = rng.normal(size=(400, 3))
    for seed in range(5):
        centers, labels, inertia = kmeans(X, 4, seed=seed)
        # Each point sits with its nearest center, and each center is the mean of its points.
        d2 = ((X[:, None] - centers[None]) ** 2).sum(-1)
        assert (labels == d2.argmin(1)).all()
        for j in range(4):
            assert np.allclose(centers[j], X[labels == j].mean(0))
        assert np.isclose(inertia, d2.min(1).sum())
    # Convergence does not depend on where the data sits: shifting it far from the origin
    # (where np.allclose's tolerance would grow to ~100) gives the same clustering.
    for shift in (1e7, -1e7):
        c2, l2, i2 = kmeans(X + shift, 4, seed=0)
        c0, l0, i0 = kmeans(X, 4, seed=0)
        assert (l2 == l0).all() and np.isclose(i2, i0, rtol=1e-6)


def test_attention_card_prints_what_its_explanation_says():
    _, out = run("deep-learning/io-mlc-c04")
    assert out.splitlines() == ["(5, 8) True"]


def test_mha_matches_a_per_head_loop():
    import numpy as np

    ns = run("deep-learning/io-mlc-c04")[0]
    mha = ns["multi_head_attention"]
    rng = np.random.default_rng(8)
    T, D, h = 6, 12, 3
    x = rng.normal(size=(T, D))
    Wq, Wk, Wv, Wo = (rng.normal(size=(D, D)) / np.sqrt(D) for _ in range(4))
    d = D // h
    heads = []
    for i in range(h):
        s = slice(i * d, (i + 1) * d)
        q, k, v = x @ Wq[:, s], x @ Wk[:, s], x @ Wv[:, s]
        out = np.zeros((T, d))
        for t in range(T):  # token t attends to 0..t only
            sc = q[t] @ k[: t + 1].T / np.sqrt(d)
            a = np.exp(sc - sc.max())
            out[t] = (a / a.sum()) @ v[: t + 1]
        heads.append(out)
    assert np.allclose(mha(x, Wq, Wk, Wv, Wo, h), np.concatenate(heads, 1) @ Wo)
    # Changing a later token never changes earlier outputs.
    x2 = x.copy()
    x2[-1] += 5
    assert np.allclose(mha(x, Wq, Wk, Wv, Wo, h)[:-1], mha(x2, Wq, Wk, Wv, Wo, h)[:-1])


def test_sampling_card_prints_what_its_explanation_says():
    _, out = run("machine-learning/io-mlc-c05")
    assert out.splitlines() == ["[0.2, 0.5, 0.3]", "[0.526 0.316 0.158 0.   ]"]


def test_sampling_edges_and_top_p():
    import numpy as np

    ns = run("machine-learning/io-mlc-c05")[0]
    sample, top_p = ns["sample_categorical"], ns["top_p_filter"]

    class Fixed:  # a stand-in rng that returns a chosen u
        def __init__(self, u):
            self.u = u

        def random(self):
            return self.u

    probs = [0.0, 0.25, 0.0, 0.75]
    assert sample(probs, Fixed(0.0)) == 1  # a zero-probability bucket is never chosen
    assert sample(probs, Fixed(0.25)) == 3  # u on a boundary goes to the next bucket
    assert sample(probs, Fixed(0.999999)) == 3
    rng = np.random.default_rng(9)
    for _ in range(200):
        logits = rng.normal(size=10) * 2
        p = rng.uniform(0.05, 0.95)
        out = top_p(logits, p=p)
        assert np.isclose(out.sum(), 1) and out[logits.argmax()] > 0
        full = np.exp(logits - logits.max())
        full /= full.sum()
        kept = np.sort(full[out > 0])[::-1]
        assert kept[:-1].sum() < p <= kept.sum() + 1e-12  # the smallest set whose mass reaches p
    # Temperature near zero keeps only the argmax.
    assert top_p(np.array([1.0, 2.0, 0.5]), p=0.99, temperature=1e-3).tolist() == [0.0, 1.0, 0.0]
