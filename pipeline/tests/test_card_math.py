"""Catches multi-letter names written bare inside card math.

KaTeX draws a bare `Var(X)` or `MSE` as a product of italic one-letter variables (V·a·r). Functions
and operators need `\\log`, `\\max`, `\\operatorname{Var}`; names need `\\mathrm{}`/`\\text{}`. The
fixes live in pipeline/overrides/interview.yaml; this test keeps a re-extraction or a new card from
bringing the bare form back. The list holds names that cards have actually used.
"""

import re

from study_pipeline.config import CONTENT

NAMES = (
    # functions KaTeX has a command for
    "log|ln|exp|max|min|sin|cos|tan|arg|lim|sup|inf|det|Pr"
    # operators, distributions and named quantities written as words
    "|Var|Cov|Bern|Bin|Poisson|Gamma|Beta|sigmoid|Lift|MSE|MAE|RMSE|RMSLE|SSE|SST|SSR|INF"
    "|recall|precision|Cost|LossFunction|LogarithmicLoss|Regularization|approx"
)
# Not after a backslash or a letter (\log, \Gamma, \operatorname{Var}), not followed by a letter.
BARE = re.compile(rf"(?<![\\A-Za-z])({NAMES})(?![A-Za-z])")
MATH = re.compile(r"\$\$([\s\S]+?)\$\$|(?<![\\$])\$([^$\n]+?)\$")
CODE = re.compile(r"```[\s\S]*?```|`[^`\n]*`")
# Text inside these is not drawn as math variables.
TEXT = re.compile(r"\\(?:text|mathrm|operatorname|mathit)\{[^{}]*\}")


def test_no_bare_multiletter_names_in_math():
    hits = []
    for path in sorted(CONTENT.rglob("*.md")):
        src = CODE.sub("", path.read_text())
        for m in MATH.finditer(src):
            expr = TEXT.sub("", m.group(1) or m.group(2))
            hits += [f"{path.name}: {n.group(1)} in ${expr.strip()[:80]}$" for n in BARE.finditer(expr)]
    assert not hits, "\n".join(hits)
