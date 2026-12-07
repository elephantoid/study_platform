"""Runs the Python code on the MLOps interview cards (io-mlops-*), pinned by hash.

Same rule as test_interview_code.py: after a change, read the new block and update its pin by hand.
"""

import contextlib
import hashlib
import io
import math
import random
import re
from statistics import NormalDist, fmean, variance

from study_pipeline.config import CONTENT

PINS = {
    "ml-systems/io-mlops-c01": ["50576185ece0083380320c602f3f860c2b717364cfb48f97acfbed7e19143a0f"],
}


def run(card: str) -> tuple[dict, str]:
    text = (CONTENT / "questions" / f"{card}.md").read_text()
    found = re.findall(r"```python\n(.*?)```", text, re.S)
    hashes = [hashlib.sha256(b.encode()).hexdigest() for b in found]
    assert hashes == PINS[card], f"{card}: code changed; read it, then update PINS: {hashes}"
    ns: dict = {}
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        exec(compile(found[0], card, "exec"), ns)
    return ns, out.getvalue()


def test_ab_card_prints_what_its_explanation_says():
    _, out = run("ml-systems/io-mlops-c01")
    assert out.splitlines() == ["745644", "0.36"]


def test_sample_size_gives_the_planned_power():
    n_of = run("ml-systems/io-mlops-c01")[0]["sample_size_per_arm"]
    z = NormalDist()
    for p, d in [(0.05, 0.001), (0.2, 0.01), (0.5, 0.02)]:
        n = n_of(p, d)
        # Power of the two-sided z-test at this n, with the variance the card assumes.
        se = math.sqrt(2 * p * (1 - p) / n)
        power = 1 - z.cdf(z.inv_cdf(0.975) - d / se)
        assert 0.8 <= power < 0.8001
        assert n_of(p, d / 2) in range(4 * n - 4, 4 * n + 4)  # half the effect, four times the sample


def test_cuped_keeps_the_effect_and_cuts_variance_by_one_minus_rho_squared():
    cuped = run("ml-systems/io-mlops-c01")[0]["cuped"]
    rng = random.Random(10)
    pre = [rng.gauss(10, 3) for _ in range(40_000)]
    arm = [i % 2 for i in range(40_000)]
    post = [0.8 * a + rng.gauss(2, 1.8) + 0.3 * t for a, t in zip(pre, arm)]  # true effect 0.3
    adj = cuped(post, pre)

    def effect(y):
        return fmean(v for v, t in zip(y, arm) if t) - fmean(v for v, t in zip(y, arm) if not t)

    assert abs(effect(adj) - 0.3) < 0.03 and abs(effect(adj) - effect(post)) < 0.06
    rho2 = 0.8**2 * 9 / (0.8**2 * 9 + 1.8**2)
    assert abs(variance(adj) / variance(post) - (1 - rho2)) < 0.02
