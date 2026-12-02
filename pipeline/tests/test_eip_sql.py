"""Exam-track SQL questions are checked by running them (PR 3 rule: SQL 정답은 실행 검증).

Every eip mcq whose `## 문제` holds a ```sql block must be listed in VERIFY. The block is
taken from the card file itself, run on an empty in-memory SQLite database, and the probe
query's first value must equal the card's choices[answerIndex]. A probe of None means the
block's own last statement is the question.
"""

import re
import sqlite3

import pytest

from study_pipeline import check
from study_pipeline.config import CONTENT

VERIFY = {
    "eip-db-q008": "SELECT COUNT(*) FROM 상품",
    "eip-db-q011": "SELECT r FROM (SELECT 이름, RANK() OVER (ORDER BY 점수 DESC) AS r FROM 점수) WHERE 이름 = '정'",
    "eip-db-q014": None,
    "eip-db-q023": "SELECT COUNT(*) FROM 로그",
    "eip-db-q031": None,
    "eip-db-q032": None,
    "eip-db-q036": None,
}

_SQL = re.compile(r"```sql\n(.*?)```", re.S)


def _cards():
    for path in sorted((CONTENT / "questions").rglob("eip-*.md")):
        front, body = check.split_front(path.read_text())
        prompt = body.split("\n## 해설")[0]
        if front.get("type") == "mcq" and _SQL.search(prompt):
            yield front, _SQL.search(prompt).group(1)


def test_every_sql_question_is_verified():
    found = {f["id"] for f, _ in _cards()}
    assert found == set(VERIFY), f"add to VERIFY: {found - set(VERIFY)}; stale: {set(VERIFY) - found}"


@pytest.mark.parametrize("front,sql", list(_cards()), ids=lambda x: x["id"] if isinstance(x, dict) else "")
def test_sql_answer_matches_execution(front, sql):
    db = sqlite3.connect(":memory:", isolation_level=None)
    statements = [s.strip() for s in sql.split(";") if s.strip()]
    for s in statements[:-1] if VERIFY[front["id"]] is None else statements:
        db.execute(s)
    probe = VERIFY[front["id"]] or statements[-1]
    got = db.execute(probe).fetchone()[0]
    assert str(got) == front["choices"][front["answerIndex"]], f"{front['id']}: ran {got!r}"
