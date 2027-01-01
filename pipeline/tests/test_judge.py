"""Hand-coding hidden tests (CONTRACT §3.6, docs/AI_INTERVIEWER.md §5.4 B2).

- Every `content/judge/<cardId>/<slug>_test.py` is pinned by hash (like test_interview_code.py, so the
  pre-commit hook never runs code nobody has read) and the card's model solution passes it through
  the real judge (`judge/judge.py`, in-process: trusted repo code).
- The schema and `ingest check` rules for `slug` and the judge directory.
"""

import hashlib
import json
import re
import sys

import jsonschema
import pytest

from study_pipeline import check
from study_pipeline.check import split_front
from study_pipeline.config import CONTENT, ROOT, SCHEMA

sys.path.insert(0, str(ROOT / "judge"))
import judge  # noqa: E402

# "<cardId>/<slug>": sha256 of the hidden test file. After a change, read the file, then update by hand.
PINS: dict[str, str] = {}


def judge_files():
    root = CONTENT / "judge"
    return sorted(root.glob("*/*_test.py")) if root.is_dir() else []


def card_path(card_id: str):
    for path in (CONTENT / "questions").rglob("*.md"):
        if split_front(path.read_text())[0].get("id") == card_id:
            return path
    raise AssertionError(f"no card {card_id}")


def test_every_hidden_test_is_pinned():
    seen = {f"{p.parent.name}/{p.name.removesuffix('_test.py')}": hashlib.sha256(p.read_bytes()).hexdigest() for p in judge_files()}
    assert seen == PINS, f"hidden tests changed; read them, then update PINS: {seen}"


@pytest.mark.parametrize("path", judge_files(), ids=lambda p: f"{p.parent.name}/{p.name}")
def test_the_model_solution_passes_its_hidden_test(path):
    tests = path.read_text()
    entry = judge.load_tests(tests)[0]
    body = card_path(path.parent.name).read_text()
    blocks = [b for b in re.findall(r"```python\n(.*?)```", body, re.S) if re.search(rf"^def {entry}\(", b, re.M)]
    assert blocks, f"{path.parent.name}: no ```python block defines {entry}()"
    result = judge.run(blocks[0], tests)
    assert (result["passed"], result["timedOut"]) == (result["total"], False), result


# --- schema and ingest check rules ---

V = jsonschema.Draft202012Validator({**json.loads(SCHEMA.read_text()), "$ref": "#/$defs/question"})
PROBLEM = {"title": "정렬 배열 두 수의 합", "selfMade": True, "slug": "pair_sum", "keyIdea": "투 포인터", "time": "O(n)", "space": "O(1)"}


def coding_errors(problem: dict) -> list[str]:
    from test_interview_schema import Q  # the complete interview card fixture

    card = {**Q, "topicId": "algorithm", "scopeRefs": ["c-array-hash"], "coding": {"pattern": "투 포인터", "problems": [problem]}}
    return [e.message for e in V.iter_errors(card)]


def test_slug_is_for_self_made_problems_only():
    assert coding_errors(PROBLEM) == []
    assert coding_errors({**PROBLEM, "selfMade": False, "url": "https://leetcode.com/problems/two-sum/"})
    assert coding_errors({**PROBLEM, "slug": "Pair-Sum"})


def write(tmp_path, files: dict[str, str]):
    for rel, text in files.items():
        (tmp_path / rel).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / rel).write_text(text)


def front(*problems):
    return {"id": "c1", "coding": {"pattern": "p", "problems": list(problems)}}


def test_judge_files_match_slugged_problems(tmp_path):
    write(tmp_path, {"judge/c1/pair_sum_test.py": "ENTRY = 'pair_sum'"})
    assert check.judge_errors(tmp_path, [front(PROBLEM)]) == []


def test_judge_errors_name_each_mismatch(tmp_path):
    write(tmp_path, {
        "judge/c1/other_test.py": "",
        "judge/c1/notes.md": "",
        "judge/c9/pair_sum_test.py": "",
        "judge/stray.txt": "",
    })
    errs = check.judge_errors(tmp_path, [front(PROBLEM, {**PROBLEM, "title": "dup"}, {**PROBLEM, "selfMade": False, "slug": "ext"})])
    assert errs == [
        "c1: duplicate problem slug pair_sum",
        "c1: problem ext: only self-made problems have a slug (a hidden test)",
        "judge/c1/notes.md: only <slug>_test.py files belong here",
        "judge/c1/other_test.py: no self-made problem with slug other on card c1",
        "judge/c9/pair_sum_test.py: no self-made problem with slug pair_sum on card c9",
        "judge/stray.txt: expected a card directory",
        "c1: problem pair_sum has a slug but no judge/c1/pair_sum_test.py",
    ]


def test_a_malformed_slug_is_left_to_the_schema_check(tmp_path):
    # `slug: []` is a schema error; judge_errors must not crash on it (Codex B2 P2).
    assert check.judge_errors(tmp_path, [front({**PROBLEM, "slug": []}), {"id": "c2", "coding": "x"}]) == []


def test_a_hidden_test_must_fit_one_judge_request(tmp_path):
    write(tmp_path, {"judge/c1/pair_sum_test.py": "#" * (check.MAX_JUDGE_TEST_BYTES + 1)})
    assert check.judge_errors(tmp_path, [front(PROBLEM)]) == [
        f"judge/c1/pair_sum_test.py: hidden test over {check.MAX_JUDGE_TEST_BYTES} bytes (the judge request limit)",
        "c1: problem pair_sum has a slug but no judge/c1/pair_sum_test.py",
    ]


def test_the_repo_has_no_judge_errors():
    fronts = [split_front(p.read_text())[0] for p in (CONTENT / "questions").rglob("*.md")]
    assert check.judge_errors(CONTENT, fronts) == []
