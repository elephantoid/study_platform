"""Finance exam scope manifests (pipeline/manifests/cim-2026.json, cca-2027.json) match the official format.

Official numbers (docs/EXAMS_FINANCE.md §1·§2, checked 2026-12-02): 투자자산운용사 100 questions in
3 subjects (20/30/50, fail below 40%); 신용분석사 500 points in 4 subjects over two parts.
"""

import json
import re

import pytest

from study_pipeline.config import MANIFEST_DIR

ID = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")


def load(standard: str) -> dict:
    return json.loads((MANIFEST_DIR / f"{standard}.json").read_text())


def numbered(rows: list[dict]) -> bool:
    return [r["no"] for r in rows] == list(range(1, len(rows) + 1))


@pytest.mark.parametrize("standard", ["cim-2026", "cca-2027"])
def test_tree_shape(standard):
    m = load(standard)
    assert m["standard"] == standard and m["url"].startswith("https://")
    assert numbered(m["subjects"])
    ids = []
    for s in m["subjects"]:
        ids.append(s["topicId"])
        assert numbered(s["items"]) and s["items"]
        for i in s["items"]:
            ids.append(i["topicId"])
            assert i["topicId"].startswith(s["topicId"] + "-")
            assert numbered(i["details"]) and i["details"]
            for d in i["details"]:
                assert numbered(d["subs"]) and d["subs"]
    assert all(ID.fullmatch(t) for t in ids)
    assert len(ids) == len(set(ids))


def test_cim_question_counts():
    m = load("cim-2026")
    assert [s["questions"] for s in m["subjects"]] == [20, 30, 50]
    for s in m["subjects"]:
        assert sum(i["questions"] for i in s["items"]) == s["questions"]
        assert s["failBelow"] == s["questions"] * 4 // 10
    assert sum(s["questions"] for s in m["subjects"]) == m["format"]["questionCount"] == 100
    volatile = {i["topicId"] for s in m["subjects"] for i in s["items"] if i["volatile"]}
    assert volatile == {"cim-s1-tax", "cim-s1-products", "cim-s1-realestate", "cim-s3-law", "cim-s3-kofia-rules"}


def test_cca_points():
    m = load("cca-2027")
    assert [s["points"] for s in m["subjects"]] == [100, 100, 200, 100]
    for s in m["subjects"]:
        assert sum(i["points"] for i in s["items"]) == s["points"]
    assert sum(s["points"] for s in m["subjects"]) == m["format"]["points"] == 500
    assert m["format"]["choiceCount"] == 5
    parts = {g["group"]: g["subjects"] for g in m["format"]["passRule"]["groupAverages"]}
    assert parts == {"1부": [1, 2], "2부": [3, 4]}
    assert all(s["part"] == ("1부" if s["no"] <= 2 else "2부") for s in m["subjects"])
