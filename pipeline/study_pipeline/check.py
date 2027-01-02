"""Validate everything under content/: schema, references, license rules. Exit non-zero on error.

Runs offline from committed files only (sources, topics, manifests, content) so CI can use it.
"""

import json
import re
import subprocess
from functools import lru_cache
from pathlib import Path

import jsonschema
import yaml

from .config import CONTENT, LECTURE_ID, MANIFEST_DIR, RAW_DIR, PAST_EXAM_LICENSE, PRIVATE_LICENSES, ROOT, SCHEMA
from .sources import load as load_sources

KINDS = {"questions": "question", "notes": "studyNote"}
LINK_ONLY_BODY_LIMIT = 600  # chars; link_only sources may carry a short summary plus links only
QUOTE_WORDS = 12  # contract allows at most one quoted sentence; 12 identical words in a row is copying
_WORD = re.compile(r"[a-z0-9']+")
_ANSWER = re.compile(r"정답:\s*([①②③④⑤⑥])")
CIRCLED = "①②③④⑤⑥"
# Model family by name prefix. Tools (claude-code, antigravity) can front several families
# (antigravity serves Gemini and Claude), so the cross-family rule (CONTRACT §3) compares models.
FAMILIES = (("openai", ("gpt-", "codex")), ("anthropic", ("claude-",)), ("google", ("gemini-", "notebooklm")))


def model_family(model: object) -> str | None:
    m = str(model or "").strip().lower()
    return next((fam for fam, prefixes in FAMILIES if m.startswith(prefixes)), None)


def review_family_errors(front: dict) -> list[str]:
    """Reviewer and generator must be different model families; `codex` must name an OpenAI model."""
    gen, rev = front.get("generation") or {}, front.get("review") or {}
    out = [f"{k}.by codex needs an OpenAI model, got {d.get('model')!r}"
           for k, d in (("generation", gen), ("review", rev)) if d.get("by") == "codex" and model_family(d.get("model")) != "openai"]
    a, b = model_family(gen.get("model")), model_family(rev.get("model"))
    if a and a == b:
        out.append(f"review model {rev.get('model')} is the same family ({a}) as generation model {gen.get('model')}")
    return out


def mcq_answer_error(front: dict, body: str) -> str | None:
    """The explanation's '정답: ③' must agree with answerIndex (the grader uses answerIndex)."""
    m = _ANSWER.search(body)
    if front.get("type") != "mcq" or not m or not isinstance(front.get("answerIndex"), int):
        return None
    said = CIRCLED.index(m.group(1))
    return None if said == front["answerIndex"] else f"explanation says 정답 {m.group(1)} but answerIndex is {front['answerIndex']}"


@lru_cache(maxsize=None)
def _transcript_shingles(lecture_id: str) -> frozenset[tuple[str, ...]] | None:
    # Ids come from unvalidated frontmatter (schema errors don't stop the loop); never let one
    # become a path outside RAW_DIR/yt.
    if not LECTURE_ID.fullmatch(lecture_id):
        return None
    p = RAW_DIR / "yt" / f"{lecture_id}.json"
    if not p.exists():
        return None  # CI has no raw transcripts; this check runs where they exist (local / pipeline)
    return shingles_of(" ".join(c["t"] for c in json.loads(p.read_text())["cues"]))


def shingles_of(text: str) -> frozenset[tuple[str, ...]]:
    """Every run of QUOTE_WORDS consecutive words in `text` (lowercased)."""
    words = _WORD.findall(text.lower())
    return frozenset(tuple(words[i:i + QUOTE_WORDS]) for i in range(len(words) - QUOTE_WORDS + 1))


def copied_span(text: str, lecture_id: str) -> str | None:
    return find_copy(text, _transcript_shingles(lecture_id))


def find_copy(text: str, shingles: frozenset[tuple[str, ...]] | None) -> str | None:
    if not shingles:
        return None
    words = _WORD.findall(text.lower())
    for i in range(len(words) - QUOTE_WORDS + 1):
        if tuple(words[i:i + QUOTE_WORDS]) in shingles:
            return " ".join(words[i:i + QUOTE_WORDS])
    return None


def split_front(text: str) -> tuple[dict, str]:
    if not text.startswith("---\n"):
        raise ValueError("missing frontmatter")
    _, fm, body = text.split("---\n", 2)
    front = yaml.safe_load(fm) or {}
    # Bare YAML dates parse as date objects; the schema wants ISO strings.
    return json.loads(json.dumps(front, default=str)), body.strip()


def load_topics() -> dict[str, dict]:
    return {t["id"]: t for t in yaml.safe_load((CONTENT / "topics.yaml").read_text())}


def manifest_segments() -> set[str]:
    p = MANIFEST_DIR / "videos.json"
    if not p.exists():
        return set()
    return {s["id"] for e in json.loads(p.read_text()).values() for v in e["videos"].values() for s in v.get("segments") or []}


def private_location_error(private: Path, repo: Path = ROOT) -> str | None:
    """A private overlay inside the repo must be git-ignored, or its cards could be committed."""
    try:
        private.resolve().relative_to(repo.resolve())
    except ValueError:
        return None  # outside the repo (the default)
    # Resolved path: a relative one would be read from the cwd (pipeline/) but matched by git from `repo`.
    r = subprocess.run(["git", "check-ignore", "-q", str(private.resolve())], cwd=repo, capture_output=True, check=False)
    if r.returncode == 0:
        return None
    return f"private overlay {private} is inside the repository but not git-ignored"  # fail closed, also without git

def past_exam_errors(f: dict, past_source: bool) -> list[str]:
    """CONTRACT §3.5: pastExam goes with a past-exam source, and a disputed answer needs its resolution."""
    pe = f.get("pastExam")
    if past_source != (pe is not None):
        return ["past-exam source and pastExam go together"]
    if not isinstance(pe, dict) or not isinstance(pe.get("refs"), list):
        return []  # the schema already reported the shape
    answers = {r["answerIndex"] for r in pe["refs"] if isinstance(r, dict) and isinstance(r.get("answerIndex"), int)}
    n = len(f.get("choices") or [])
    out = [f"pastExam ref answerIndex {a} is out of range" for a in sorted(answers) if a >= n]
    resolution = pe.get("resolution")
    if (len(answers) > 1 or answers - {f.get("answerIndex")}) and not (isinstance(resolution, str) and resolution.strip()):
        out.append(f"pastExam refs answer {sorted(answers)} but answerIndex is {f.get('answerIndex')}; needs resolution")
    return out



def _subjects_ok(subjects: object) -> bool:
    """`subjects` has the shape the server deserializes (loader.rs ExamSubject: integer `no` at every
    level, string `topicId` on 주요항목)."""
    def nums(xs: object, key: str | None) -> bool:
        return isinstance(xs, list) and all(
            isinstance(x, dict) and type(x.get("no")) is int and x["no"] >= 0 and (key is None or key in x) for x in xs)
    if not nums(subjects, "items"):
        return False
    for s in subjects:
        if not nums(s["items"], "details") or not all(isinstance(i.get("topicId"), str) for i in s["items"]):
            return False
        for i in s["items"]:
            if not nums(i["details"], "subs") or not all(nums(d["subs"], None) for d in i["details"]):
                return False
    return True


@lru_cache(maxsize=None)
def _exam_files() -> tuple[dict[str, dict], tuple[str, ...]]:
    """Read `pipeline/manifests/exams/*.json` with the server loader's rules (fail closed): a file that does
    not parse, lacks `standard`/`subjects`, has a name other than `<standard>.json`, declares not exactly
    one of examSpec/trackSpec, or whose spec or subjects are malformed is an error and is left out."""
    schema = json.loads(SCHEMA.read_text())
    out, problems = {}, []
    for p in sorted((MANIFEST_DIR / "exams").glob("*.json")):
        name = f"exams/{p.name}"
        try:
            t = json.loads(p.read_text())
        except ValueError as e:
            problems.append(f"{name}: invalid JSON ({e})")
            continue
        if not isinstance(t, dict) or not isinstance(t.get("standard"), str) or "subjects" not in t:
            problems.append(f"{name}: needs a string `standard` and `subjects`")
            continue
        if p.stem != t["standard"]:
            problems.append(f"{name}: file name must be <standard>.json ({t['standard']})")
            continue
        if ("examSpec" in t) == ("trackSpec" in t):
            problems.append(f"{name}: declare exactly one of examSpec and trackSpec")
            continue
        key = "examSpec" if "examSpec" in t else "trackSpec"
        v_spec = jsonschema.Draft202012Validator({**schema, "$ref": f"#/$defs/{key}"})
        if errs := [f"{name} {key}: {e.message}" for e in v_spec.iter_errors(t[key])]:
            problems += errs
            continue
        if not _subjects_ok(t["subjects"]):
            problems.append(f"{name}: subjects need integer `no` at every level and a string `topicId` per 주요항목")
            continue
        out[t["standard"]] = t
    roots: dict[str, set[str]] = {}
    for t in out.values():
        roots.setdefault(track_spec(t)["track"], set()).add(track_spec(t)["rootTopic"])
    problems += [f"exams: track {tr} has more than one rootTopic {sorted(r)}" for tr, r in roots.items() if len(r) > 1]
    return out, tuple(problems)


@lru_cache(maxsize=None)
def exam_manifests() -> dict[str, dict]:
    """{examStandard: manifest} for every valid `pipeline/manifests/exams/*.json` (invalid ones are errors in check()).

    examSpec = full mock-exam structure (eip). trackSpec = its track part only (track, rootTopic, name,
    choiceCount) for exams whose structure does not fit examSpec, e.g. cim·cca with per-subject question
    counts (CONTRACT §3.4). A manifest declares exactly one of them."""
    return _exam_files()[0]


def track_spec(t: dict) -> dict:
    """The track part every exam manifest has: examSpec, or trackSpec when there is no examSpec."""
    return t.get("examSpec") or t["trackSpec"]


def exam_tracks() -> dict[str, str]:
    """{track roleId: root topic id} from the examSpecs and trackSpecs (docs/CONTRACT.md §3.2)."""
    return {track_spec(t)["track"]: track_spec(t)["rootTopic"] for t in exam_manifests().values()}


@lru_cache(maxsize=None)
def syllabus(standard: str) -> dict[str, str] | None:
    """`pipeline/manifests/exams/<standard>.json` as {세세항목 ref "s.i.d.x": 주요항목 topicId}; None if missing."""
    t = exam_manifests().get(standard)
    if t is None:
        return None
    return {
        f"{s['no']}.{i['no']}.{d['no']}.{x['no']}": i["topicId"]
        for s in t["subjects"]
        for i in s["items"]
        for d in i["details"]
        for x in d["subs"]
    }


@lru_cache(maxsize=None)
def volatile_topics(standard: str) -> frozenset[str]:
    """Item topicIds marked `volatile` in an exam manifest: laws, tax, rules that get amended."""
    t = exam_manifests().get(standard)
    if t is None:
        return frozenset()
    return frozenset(i["topicId"] for s in t["subjects"] for i in s["items"] if i.get("volatile"))


def coverage(standard: str, questions) -> dict[str, dict[str, int]]:
    """{세세항목 ref: {"concept": n, "mcq": n}} over the cards tagged with `standard`."""
    out = {ref: {"concept": 0, "mcq": 0} for ref in syllabus(standard) or {}}
    for f in questions:
        if standard in (f.get("examStandards") or []):
            for ref in f.get("syllabusRefs") or []:
                if ref in out and f.get("type") in ("concept", "mcq"):
                    out[ref][f["type"]] += 1
    return out


def coverage_gaps(standard: str, questions) -> list[str]:
    """A subject is all or nothing: once it has a card, every 세세항목 in it needs a concept and an mcq."""
    cov = coverage(standard, questions)
    started = {ref.split(".")[0] for ref, n in cov.items() if n["concept"] or n["mcq"]}
    return [
        f"{standard} {ref}: {', '.join(t for t in ('concept', 'mcq') if not n[t])} card missing"
        for ref, n in cov.items()
        if ref.split(".")[0] in started and not (n["concept"] and n["mcq"])
    ]


INTERVIEW_MANIFEST = MANIFEST_DIR / "interview" / "bigtech-2027.json"
# Interview design-case cards walk the Meta/Amazon design rubric in this order (CONTRACT §3.6).
DESIGN_SECTIONS = ("### 요구사항", "### 추정", "### 설계", "### 병목", "### 트레이드오프")


@lru_cache(maxsize=1)
def interview_manifest() -> dict | None:
    """The interview scope manifest (domains → topics), or None if missing (then scopeRefs cards are errors)."""
    try:
        return json.loads(INTERVIEW_MANIFEST.read_text())
    except FileNotFoundError:
        return None


def interview_topics() -> dict[str, tuple[dict, dict]]:
    """{scope topic id: (domain, topic)} from the interview manifest."""
    m = interview_manifest() or {"domains": []}
    return {t["id"]: (d, t) for d in m["domains"] for t in d["topics"]}


def interview_manifest_errors(topics: dict[str, dict]) -> list[str]:
    m = interview_manifest()
    if m is None:
        return [f"{INTERVIEW_MANIFEST.name}: missing"]
    errors, seen = [], set()
    for d in m["domains"]:
        for tid in d["cardTopics"]:
            if tid not in topics:
                errors.append(f"{INTERVIEW_MANIFEST.name}: domain {d['id']} cardTopic {tid} is not a topic")
        for t in d["topics"]:
            if t["id"] in seen:
                errors.append(f"{INTERVIEW_MANIFEST.name}: duplicate scope topic {t['id']}")
            seen.add(t["id"])
    return errors


# Shortest letter run of a criterion that a probe may not repeat (server: interviewer::LEAK_NGRAM_CHARS).
PROBE_LEAK_CHARS = 4


def _letters(s: str) -> str:
    return "".join(c for c in s if c.isalnum()).lower()


def probe_errors(f: dict, body: str) -> list[str]:
    """`rubric.criteria[].probeKo` points at a criterion without saying it (CONTRACT §3.1): it may not repeat a
    PROBE_LEAK_CHARS-letter run of any criterion desc that the `## 문제` section does not already show."""
    criteria = (f.get("rubric") or {}).get("criteria") or []
    question = _letters(body.split("\n## ", 1)[0])
    errors = []
    for c in criteria:
        probe = _letters(c.get("probeKo") or "")
        if not probe:
            continue
        for other in criteria:
            desc = _letters(other.get("desc") or "")
            runs = (desc[i:i + PROBE_LEAK_CHARS] for i in range(len(desc) - PROBE_LEAK_CHARS + 1))
            if hit := next((r for r in runs if r in probe and r not in question), None):
                errors.append(f"rubric {c.get('id')} probeKo repeats {other.get('id')} desc: {hit!r}")
                break
    return errors


def interview_errors(f: dict, body: str) -> list[str]:
    """Rules for interview-track cards (scopeRefs) that the schema cannot express (CONTRACT §3.6)."""
    refs = f.get("scopeRefs")
    if not refs:
        return []
    scope = interview_topics()
    errors = [f"scopeRef {r} not in {INTERVIEW_MANIFEST.name}" for r in refs if r not in scope]
    if refs[0] not in scope:
        return errors
    domain, topic = scope[refs[0]]
    if f.get("topicId") not in domain["cardTopics"]:
        errors.append(f"topic {f.get('topicId')} is not a {domain['id']} topic ({', '.join(domain['cardTopics'])})")
    if "\n## 해설" not in body:
        errors.append("interview card needs a '## 해설' section (the deep answer)")
    if topic.get("template") == "design" and f.get("type") == "open":
        expl = body.split("\n## 해설", 1)[-1]
        found = {h: m.start() for h in DESIGN_SECTIONS if (m := re.search(rf"^{re.escape(h)}\s*$", expl, re.M))}
        missing = [h for h in DESIGN_SECTIONS if h not in found]
        if missing:
            errors.append(f"design case needs {', '.join(missing)} under '## 해설'")
        elif sorted(DESIGN_SECTIONS, key=found.__getitem__) != list(DESIGN_SECTIONS):
            errors.append(f"design case sections must be in this order: {', '.join(DESIGN_SECTIONS)}")
    if (topic.get("template") == "pattern") != ("coding" in f):
        errors.append("coding block goes with coding-pattern scope topics only" if "coding" in f
                      else f"coding-pattern topic {refs[0]} needs a coding block")
    return errors


# server/src/content/loader.rs MAX_JUDGE_TEST_BYTES: one judge request is at most 256 KiB of JSON.
MAX_JUDGE_TEST_BYTES = 96 * 1024


def judge_errors(content: Path, fronts, private: Path | None = None) -> list[str]:
    """Hidden tests of self-made coding problems (CONTRACT §3.6, B2): `judge/<cardId>/<slug>_test.py` in
    content/ or the private overlay, exactly one per problem with a `slug`, nothing else. Same rules as the
    server loader."""
    errors, wanted = [], set()
    for f in fronts:
        seen = set()
        coding = f.get("coding")
        for p in (coding.get("problems") if isinstance(coding, dict) else None) or []:
            slug = p.get("slug") if isinstance(p, dict) else None
            if not isinstance(slug, str):
                continue  # absent, or malformed (the schema check already reported it)
            if not p.get("selfMade"):
                errors.append(f"{f['id']}: problem {slug}: only self-made problems have a slug (a hidden test)")
            elif slug in seen:
                errors.append(f"{f['id']}: duplicate problem slug {slug}")
            else:
                seen.add(slug)
                wanted.add((f["id"], slug))
    found = set()
    for base, tag in [(content, "")] + ([(private, "private:")] if private else []):
        root = base / "judge"
        for d in sorted(root.iterdir()) if root.is_dir() else []:
            if d.is_symlink() or not d.is_dir():
                errors.append(f"{tag}judge/{d.name}: expected a card directory")
                continue
            for file in sorted(d.iterdir()):
                rel, key = f"{tag}judge/{d.name}/{file.name}", (d.name, file.name.removesuffix("_test.py"))
                if not file.name.endswith("_test.py") or file.is_symlink() or not file.is_file():
                    errors.append(f"{rel}: only <slug>_test.py files belong here")
                elif key not in wanted:
                    errors.append(f"{rel}: no self-made problem with slug {key[1]} on card {d.name}")
                elif key in found:
                    errors.append(f"{rel}: this problem already has a hidden test")
                elif file.stat().st_size > MAX_JUDGE_TEST_BYTES:
                    errors.append(f"{rel}: hidden test over {MAX_JUDGE_TEST_BYTES} bytes (the judge request limit)")
                else:
                    found.add(key)
    errors += [f"{c}: problem {s} has a slug but no judge/{c}/{s}_test.py" for c, s in sorted(wanted - found)]
    return errors


def interview_coverage(fronts) -> dict[str, int]:
    """Visible scopeRefs cards per scope topic, counted by the first ref only (CONTRACT §3.6)."""
    out = {tid: 0 for tid in interview_topics()}
    for f in fronts:
        refs = f.get("scopeRefs") or []
        if refs and not f.get("hidden") and refs[0] in out:
            out[refs[0]] += 1
    return out


def under(topics: dict[str, dict], tid: str | None, root: str) -> bool:
    seen = set()
    while tid and tid not in seen:
        if tid == root:
            return True
        seen.add(tid)
        tid = (topics.get(tid) or {}).get("parentId")
    return False


def check(content: Path = CONTENT, require_transcripts: bool = False,
          private: Path | None = None) -> tuple[list[str], list[str]]:
    schema = json.loads(SCHEMA.read_text())
    v = {k: jsonschema.Draft202012Validator({**schema, "$ref": f"#/$defs/{d}"}) for k, d in KINDS.items()}
    v_topic = jsonschema.Draft202012Validator({**schema, "$ref": "#/$defs/topic"})
    errors, warnings = [], []

    topics = load_topics()
    for t in topics.values():
        errors += [f"topics.yaml {t['id']}: {e.message}" for e in v_topic.iter_errors(t)]
        if t.get("parentId") and t["parentId"] not in topics:
            errors.append(f"topics.yaml {t['id']}: unknown parentId {t['parentId']}")
    sources = {s.id: s for s in load_sources()}
    errors += _exam_files()[1]
    errors += interview_manifest_errors(topics)
    for std, t in exam_manifests().items():
        if track_spec(t)["rootTopic"] not in topics:
            errors.append(f"manifest {std}: rootTopic {track_spec(t)['rootTopic']} is not a topic")

    docs: dict[str, dict[str, tuple[Path, dict, str]]] = {k: {} for k in KINDS}
    overlay = private is not None and (private / "questions").is_dir()
    if overlay and (e := private_location_error(private)):
        errors.append(e)
        overlay = False
    for kind in KINDS:
        roots = [(content, "")] + ([(private, "private:")] if overlay and kind == "questions" else [])
        for root, prefix, path in [(r, p, x) for r, p in roots for x in sorted((r / kind).rglob("*.md"))]:
            rel = f"{prefix}{path.relative_to(root)}"
            try:
                front, body = split_front(path.read_text())
            except ValueError as e:
                errors.append(f"{rel}: {e}")
                continue
            errors += [f"{rel}: {e.message}" for e in v[kind].iter_errors(front)]
            fid = front.get("id")
            if path.stem != fid:
                errors.append(f"{rel}: file name must equal id ({fid})")
            if fid in docs[kind]:
                errors.append(f"{rel}: duplicate id {fid}")
            docs[kind][fid] = (rel, front, body)

    segments = manifest_segments()

    for kind, items in docs.items():
        for fid, (rel, f, body) in items.items():
            src = sources.get(f.get("sourceId"))
            in_private = str(rel).startswith("private:")
            if src is not None and in_private != (src.license in PRIVATE_LICENSES):
                errors.append(f"{rel}: private overlay cards must cite a {' or '.join(PRIVATE_LICENSES)} source" if in_private
                              else f"{rel}: {src.license} source {src.id} must not be used in public content/")
            if src is not None and kind == "questions":
                errors += [f"{rel}: {e}" for e in past_exam_errors(f, src.license == PAST_EXAM_LICENSE)]
            if src is None:
                errors.append(f"{rel}: unknown sourceId {f.get('sourceId')}")
            elif src.reuse == "link_only":
                if len(body) > LINK_ONLY_BODY_LIMIT:
                    errors.append(f"{rel}: source {src.id} is link_only; body {len(body)} chars > {LINK_ONLY_BODY_LIMIT}")
            elif src.reuse == "summary_link":
                seg = (f.get("reviewTarget") or {}).get("segmentId") or ""
                lid = seg.rsplit("-s", 1)[0]
                # Whole frontmatter: rubric and followUps live there, not in the body.
                text = body + "\n" + yaml.safe_dump(f, allow_unicode=True)
                if not lid:
                    # No lecture to compare against means no copy check; don't let that pass silently.
                    errors.append(f"{rel}: source {src.id} is summary_link; needs reviewTarget.segmentId for the copy check")
                elif hit := copied_span(text, lid):
                    errors.append(f"{rel}: copies {QUOTE_WORDS}+ consecutive transcript words: \"{hit}\"")
                elif require_transcripts and _transcript_shingles(lid) is None:
                    # Fail closed where transcripts are expected (local hook); CI has none and skips.
                    errors.append(f"{rel}: no transcript for {lid}; copy check could not run")
            elif src.reuse != "verbatim":
                errors.append(f"{rel}: unknown reuse policy {src.reuse!r}")  # fail closed
            if (tid := f.get("topicId")) and tid not in topics:
                errors.append(f"{rel}: unknown topicId {tid}")
            errors += [f"{rel}: {e}" for e in review_family_errors(f)]
            if kind == "questions":
                if err := mcq_answer_error(f, body):
                    errors.append(f"{rel}: {err}")
                if not body.startswith("## 문제"):
                    errors.append(f"{rel}: body must start with '## 문제'")
                if f.get("type") == "concept" and "\n## 해설" not in body:
                    errors.append(f"{rel}: concept question needs a '## 해설' section")
                if f.get("type") == "mcq" and "\n## 해설" not in body:
                    errors.append(f"{rel}: mcq question needs a '## 해설' section (shown only after the answer)")
                rt = f.get("reviewTarget") or {}
                if cid := rt.get("cardId"):
                    target = docs["questions"].get(cid)
                    if target is None:
                        errors.append(f"{rel}: reviewTarget.cardId {cid} not found")
                    elif cid == fid or target[1].get("type") != "concept":
                        errors.append(f"{rel}: reviewTarget.cardId {cid} must be another concept card")
                    elif target[1].get("hidden") and not f.get("hidden"):
                        errors.append(f"{rel}: reviewTarget.cardId {cid} is hidden")  # 노출 카드가 404 로 가면 안 된다
                    elif str(target[0]).startswith("private:") and not str(rel).startswith("private:"):
                        # 오버레이가 없는 곳(CI·공개 이미지)에서는 대상이 없고, 비공개 id 가 공개 파일에 남는다
                        errors.append(f"{rel}: public card may not target private overlay card {cid}")
                for track, root in exam_tracks().items():
                    if (track in (f.get("roles") or [])) != under(topics, f.get("topicId"), root):
                        errors.append(f"{rel}: role {track} and a topic under {root} go together")
                if any(f.get("topicId") in volatile_topics(std) for std in f.get("examStandards") or []):
                    missing = [k for k in ("basis", "asOf") if not f.get(k)]
                    if missing:
                        errors.append(f"{rel}: topic {f.get('topicId')} is amended over time; needs {' and '.join(missing)}")
                for std in f.get("examStandards") or []:
                    refs = syllabus(std)
                    if refs is None:
                        errors.append(f"{rel}: no syllabus manifest for {std}")
                        continue
                    spec = track_spec(exam_manifests()[std])
                    if spec["track"] not in (f.get("roles") or []):
                        errors.append(f"{rel}: examStandard {std} belongs to track {spec['track']}")
                    if f.get("type") == "mcq" and len(f.get("choices") or []) != spec["choiceCount"]:
                        errors.append(f"{rel}: {std} mcq needs exactly {spec['choiceCount']} choices")
                    for ref in f.get("syllabusRefs") or []:
                        if ref not in refs:
                            errors.append(f"{rel}: syllabusRef {ref} not in {std}")
                        elif refs[ref] != f.get("topicId"):
                            warnings.append(f"{rel}: syllabusRef {ref} belongs to {refs[ref]}, card topic is {f.get('topicId')}")
                errors += [f"{rel}: {e}" for e in interview_errors(f, body)]
                errors += [f"{rel}: {e}" for e in probe_errors(f, body)]
                if rt.get("noteId") and rt["noteId"] not in docs["notes"]:
                    errors.append(f"{rel}: reviewTarget.noteId {rt['noteId']} not found")
                if sid := rt.get("segmentId"):
                    if sid not in segments:
                        errors.append(f"{rel}: reviewTarget.segmentId {sid} not in manifest")
    fronts = [f for _, f, _ in docs["questions"].values()]
    errors += judge_errors(content, fronts, private if overlay else None)
    for std in sorted({s for f in fronts for s in f.get("examStandards") or []}):
        warnings += coverage_gaps(std, fronts)
    return errors, warnings


def print_coverage(standard: str) -> int:
    """`ingest eip-coverage`: concept/mcq cards per 세세항목, by subject."""
    fronts = []
    for path in sorted((CONTENT / "questions").rglob("*.md")):
        try:
            fronts.append(split_front(path.read_text())[0])
        except ValueError:
            continue
    cov = coverage(standard, fronts)
    t = exam_manifests()[standard]
    for s in t["subjects"]:
        refs = [r for r in cov if r.split(".")[0] == str(s["no"])]
        done = sum(1 for r in refs if cov[r]["concept"] and cov[r]["mcq"])
        c = sum(cov[r]["concept"] for r in refs)
        m = sum(cov[r]["mcq"] for r in refs)
        print(f"{s['no']}과목 {s['name']}: 세세항목 {done}/{len(refs)} 완료, 개념 {c}, 문제 {m}")
    return 0


def interview_report(fronts) -> tuple[list[str], list[str]]:
    """Markdown lines for `ingest interview-coverage` and the gaps (topic < perTopic, domain < perDomain)."""
    m = interview_manifest()
    cov = interview_coverage(fronts)
    per_topic, per_domain = m["targets"]["perTopic"], m["targets"]["perDomain"]
    lines = [f"| 영역 | 카드 | 목표 | 주제 ≥{per_topic} | 미달 주제 |", "|---|---:|---:|---:|---|"]
    gaps = []
    for d in m["domains"]:
        ids = [t["id"] for t in d["topics"]]
        n = sum(cov[i] for i in ids)
        short = [f"{i}({cov[i]})" for i in ids if cov[i] < per_topic]
        target = max(per_domain, per_topic * len(ids))
        lines.append(f"| {d['name']} | {n} | {target} | {len(ids) - len(short)}/{len(ids)} | {', '.join(short) or '-'} |")
        gaps += [f"{d['id']}: {x} < {per_topic}" for x in short]
        if n < per_domain:
            gaps.append(f"{d['id']}: {n} cards < {per_domain}")
    return lines, gaps


def print_interview_coverage(strict: bool = False) -> int:
    """`ingest interview-coverage`: scopeRefs cards per scope topic and domain (CONTRACT §3.6).
    Report-only by default; --strict fails on any gap (turned on in CI by the last content PR)."""
    fronts = []
    for path in sorted((CONTENT / "questions").rglob("*.md")):
        try:
            fronts.append(split_front(path.read_text())[0])
        except ValueError:
            continue
    lines, gaps = interview_report(fronts)
    print("\n".join(lines))
    print(f"interview-coverage: {len(gaps)} gaps{' (strict)' if strict else ' (report only)'}")
    return 1 if strict and gaps else 0
