"""Private overlay for Self-Owned cards (docs/EXAMS_FINANCE.md §10), with synthetic cards only.

The `Self-Owned` license value arrives with the finance contract PR; until then a fake source with
that license is injected so the placement rule itself is tested.
"""

import subprocess
from dataclasses import replace

import pytest

from study_pipeline import check, sources
from study_pipeline.config import PRIVATE_LICENSES, SELF_OWNED


@pytest.fixture
def own_source(monkeypatch):
    real = sources.load()
    own = replace(real[0], id="own", license=SELF_OWNED, reuse="verbatim")
    monkeypatch.setattr(check, "load_sources", lambda: [*real, own])


SEG = sorted(check.manifest_segments())[0]


def card(cid: str, source: str) -> str:
    return (
        f"---\nid: {cid}\ntopicId: algorithm\nsourceId: {source}\ntype: concept\ndifficulty: basic\nroles: [mle]\n"
        f"reviewTarget: {{segmentId: {SEG}}}\nstatus: draft\ngeneration: {{by: claude-code, model: t, at: '2026-12-02'}}\n"
        "---\n## 문제\n\nQ\n\n## 해설\n\nA\n"
    )


def write(root, cid, text):
    d = root / "questions" / "algorithm"
    d.mkdir(parents=True, exist_ok=True)
    (d / f"{cid}.md").write_text(text)


def run(tmp_path, public: dict, private: dict | None):
    pub, priv = tmp_path / "content", tmp_path / "private"
    (pub / "questions").mkdir(parents=True)
    for cid, src in public.items():
        write(pub, cid, card(cid, src))
    for cid, src in (private or {}).items():
        write(priv, cid, card(cid, src))
    errs, _ = check.check(content=pub, private=priv if private is not None else None)
    return errs


def test_overlay_card_with_self_owned_source_passes(tmp_path, own_source):
    assert run(tmp_path, {"c1": "jbee-interview-beginner"}, {"p1": "own"}) == []


def test_overlay_card_must_cite_self_owned(tmp_path, own_source):
    errs = run(tmp_path, {}, {"p1": "jbee-interview-beginner"})
    assert errs == [f"private:questions/algorithm/p1.md: private overlay cards must cite a {' or '.join(PRIVATE_LICENSES)} source"]


def test_self_owned_in_public_content_is_refused(tmp_path, own_source):
    errs = run(tmp_path, {"c1": "own"}, None)
    assert errs == [f"questions/algorithm/c1.md: {SELF_OWNED} source own must not be used in public content/"]


def test_overlay_id_may_not_shadow_public(tmp_path, own_source):
    errs = run(tmp_path, {"c1": "jbee-interview-beginner"}, {"c1": "own"})
    assert any("duplicate id c1" in e for e in errs)


def test_missing_overlay_is_public_only(tmp_path, own_source):
    assert run(tmp_path, {"c1": "jbee-interview-beginner"}, {}) == []  # private/ without questions/


def _git(tmp_path):
    def g(*a):
        subprocess.run(["git", *a], cwd=tmp_path, check=True, capture_output=True)
    g("init", "-q")
    return g


def test_overlay_inside_repo_must_be_ignored(tmp_path):
    _git(tmp_path)
    (tmp_path / "content-private").mkdir()
    assert "not git-ignored" in check.private_location_error(tmp_path / "content-private", repo=tmp_path)
    (tmp_path / ".gitignore").write_text("content-private/\n")
    assert check.private_location_error(tmp_path / "content-private", repo=tmp_path) is None


def test_overlay_outside_repo_is_fine(tmp_path):
    (tmp_path / "repo").mkdir()
    assert check.private_location_error(tmp_path / "elsewhere", repo=tmp_path / "repo") is None


def test_repo_ignores_the_conventional_in_repo_path():
    assert check.private_location_error(check.ROOT / "content-private") is None


def test_relative_overlay_path_is_judged_where_it_is_read(tmp_path, monkeypatch):
    # `cd pipeline && ingest check` with STUDY_PRIVATE_CONTENT_DIR=content-private reads
    # <repo>/pipeline/content-private; the root-only ignore rule must not vouch for it.
    _git(tmp_path)
    (tmp_path / ".gitignore").write_text("/content-private\n")
    (tmp_path / "pipeline" / "content-private").mkdir(parents=True)
    monkeypatch.chdir(tmp_path / "pipeline")
    from pathlib import Path
    assert "not git-ignored" in check.private_location_error(Path("content-private"), repo=tmp_path)


def test_public_card_may_not_target_private_card(tmp_path, own_source):
    pub, priv = tmp_path / "content", tmp_path / "private"
    (pub / "questions").mkdir(parents=True)
    c1 = card("c1", "jbee-interview-beginner").replace(f"reviewTarget: {{segmentId: {SEG}}}",
                                                      f"reviewTarget: {{segmentId: {SEG}, cardId: p1}}")
    write(pub, "c1", c1)
    write(priv, "p1", card("p1", "own"))
    errs, _ = check.check(content=pub, private=priv)
    assert "questions/algorithm/c1.md: public card may not target private overlay card p1" in errs
