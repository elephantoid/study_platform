//! Startup loader. Reads `content/` and the lecture manifest, validates everything, and
//! returns a [`Store`] or every problem it found (fail closed: the server does not start on
//! invalid content).
//!
//! Checks follow `pipeline/study_pipeline/check.py` (schema, file name = id, unique ids,
//! references, `link_only` body length, `## 문제`/`## 해설` sections) plus contract rules the
//! schema cannot express (`followUps[].id = <questionId>-f<order>`, orders 1..3 once each,
//! `answerIndex` within `choices`). The transcript copy check needs raw transcripts that are
//! never in the repo, so it stays in `ingest check`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::Store;
use super::model::{
    Attribution, Card, CardType, ExamSpec, Interview, InterviewScope, NoteFront, QuestionFront,
    Reuse, ReviewTarget, SegmentRef, Source, Topic, TopicFront, TrackSpec, TypeCounts,
};
use super::schema::{Schemas, violations};

/// The interview scope manifest under `manifests/interview/` (CONTRACT §3.6).
const INTERVIEW_MANIFEST: &str = "bigtech-2027.json";

/// Same limit as `check.py`: a `link_only` source may carry a short summary and links only.
const LINK_ONLY_BODY_LIMIT: usize = 600;
/// No content file comes close; this bounds memory if a stray large file lands in `content/`.
const MAX_FILE_BYTES: u64 = 1024 * 1024;
/// A hidden test travels to the judge inside one JSON line of at most 256 KiB (`judge.py`
/// `MAX_REQUEST_BYTES`) together with up to 8 KiB of code; JSON escaping can double it.
/// Same limit as `check.py`.
pub const MAX_JUDGE_TEST_BYTES: usize = 96 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("content/schema.json does not compile: {0}")]
    Schema(String),
    #[error("{} content error(s):\n  {}", .0.len(), .0.join("\n  "))]
    Invalid(Vec<String>),
}

fn read(path: &Path) -> Result<String, LoadError> {
    let io_err = |source| LoadError::Io {
        path: path.to_owned(),
        source,
    };
    // symlink_metadata does not follow links: a link is refused here, and the size checked
    // below is the file's own, not the link's.
    let meta = fs::symlink_metadata(path).map_err(io_err)?;
    if !meta.file_type().is_file() {
        return Err(io_err(io::Error::other(
            "not a regular file (symlinks are not allowed)",
        )));
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(io_err(io::Error::other(format!(
            "larger than {MAX_FILE_BYTES} bytes"
        ))));
    }
    fs::read_to_string(path).map_err(io_err)
}

/// License of sources whose cards live only in the private overlay (owner decision 2026-12-02,
/// `docs/EXAMS_FINANCE.md` §10). Such cards never enter the public `content/`.
pub const SELF_OWNED: &str = "Self-Owned";
/// Past exams (CONTRACT §3.5): third-party originals kept verbatim, private overlay only.
pub const PAST_EXAM_LICENSE: &str = "Third-Party-Private";
/// Licenses whose cards live only in the private overlay.
pub const PRIVATE_LICENSES: [&str; 2] = [SELF_OWNED, PAST_EXAM_LICENSE];

/// Load and validate everything. `content_dir` holds `schema.json`, `sources.yaml`,
/// `topics.yaml`, `notes/`, `questions/`; `manifest` is `pipeline/manifests/videos.json`.
pub fn load(content_dir: &Path, manifest: &Path) -> Result<Store, LoadError> {
    load_with_private(content_dir, manifest, None)
}

/// [`load`] plus the private overlay: `private_dir/questions/**/*.md`, validated with the same
/// rules against the public schema, sources and topics. A missing directory adds nothing.
/// Overlay cards must cite a [`PRIVATE_LICENSES`] source and public cards must not.
pub fn load_with_private(
    content_dir: &Path,
    manifest: &Path,
    private_dir: Option<&Path>,
) -> Result<Store, LoadError> {
    let schema: Value = serde_json::from_str(&read(&content_dir.join("schema.json"))?)
        .map_err(|e| LoadError::Schema(e.to_string()))?;
    let schemas = Schemas::compile(&schema).map_err(LoadError::Schema)?;
    let mut errs = Vec::new();

    let sources = load_sources(&content_dir.join("sources.yaml"), &schemas, &mut errs)?;
    let topics = load_topics(&content_dir.join("topics.yaml"), &schemas, &mut errs)?;
    let topic_paths = topic_paths(&topics, &mut errs);
    let segments = load_manifest(manifest, &mut errs)?;
    let exams = load_exams(manifest, &schemas, &topics, &mut errs)?;
    let scope = load_interview(manifest, &topics, &mut errs)?;

    let known = Known {
        sources: &sources,
        topics: &topics,
    };
    let mut notes: HashMap<String, NoteFront> = HashMap::new();
    for doc in docs(content_dir, "notes", &mut errs)? {
        let Some(front) = doc.typed::<NoteFront>(&schemas.note, &mut errs) else {
            continue;
        };
        if notes.contains_key(&front.id) {
            errs.push(format!("{}: duplicate id {}", doc.rel, front.id));
            continue;
        }
        check_common(
            &doc,
            &front.id,
            &front.source_id,
            &front.topic_id,
            None,
            &known,
            &mut errs,
        );
        notes.insert(front.id.clone(), front);
    }

    // Two sets (CONTRACT §3 `hidden`): `validated` holds every card that passed every check,
    // hidden or not; `exposed` is what the store serves. Checks run on `validated` first so a
    // hidden card can never skip one. Cross-card checks added later (e.g. a card that points at
    // another card) must resolve against `validated` and reject an exposed card that points at
    // a hidden one; only the final split below may look at `hidden`.
    let mut validated: Vec<(Card, Flags)> = Vec::new();
    let mut seen = HashSet::new();
    for (doc, private) in question_docs(content_dir, private_dir, &mut errs)? {
        let Some(q) = doc.typed::<QuestionFront>(&schemas.question, &mut errs) else {
            continue;
        };
        if let Some(e) = overlay_license_error(&doc.rel, private, &q.source_id, &sources) {
            errs.push(e);
            continue;
        }
        let past_source = sources
            .get(&q.source_id)
            .is_some_and(|s| s.license == PAST_EXAM_LICENSE);
        let before_past = errs.len();
        past_exam_errors(&doc.rel, &q, past_source, &mut errs);
        if errs.len() != before_past {
            continue;
        }
        if !seen.insert(q.id.clone()) {
            errs.push(format!("{}: duplicate id {}", doc.rel, q.id));
            continue;
        }
        let hidden = q.hidden.is_some();
        let before = errs.len();
        check_common(
            &doc,
            &q.id,
            &q.source_id,
            &q.topic_id,
            q.review_target.segment_id.as_deref(),
            &known,
            &mut errs,
        );
        check_exam(&doc.rel, &q, &topic_paths, &exams, &mut errs);
        let card = build_card(
            &doc,
            q,
            &sources,
            &notes,
            &segments,
            &topic_paths,
            &scope,
            &mut errs,
        );
        if errs.len() == before {
            validated.extend(card.map(|c| (c, Flags { hidden, private })));
        }
    }
    check_card_targets(&validated, &mut errs);
    let judge = load_judge(content_dir, private_dir, &validated, &mut errs)?;

    if !errs.is_empty() {
        return Err(LoadError::Invalid(errs));
    }
    // Hidden cards never reach the store, so every route (list, single card 404, review queue
    // and stats, topic counts) leaves them out at once.
    let cards: Vec<Card> = validated
        .into_iter()
        .filter_map(|(c, f)| (!f.hidden).then_some(c))
        .collect();
    let topic_views = topic_views(&topics, &cards);
    Ok(Store::new(
        cards,
        topic_views,
        sources.into_keys().collect(),
        exams.into_iter().map(|(s, e)| (s, e.spec)).collect(),
    )
    .with_interview(scope)
    .with_judge(judge))
}

/// Hidden tests of self-made coding problems (CONTRACT §3.6, B2):
/// `judge/<cardId>/<slug>_test.py` in the content dir or the private overlay (a private card's
/// test stays private), one per problem that has a `slug`. Same rules as
/// `ingest check`: every file belongs to a self-made problem of that card with that slug, every
/// such problem has its file, nothing else lives there. Hidden cards' tests load (and are checked)
/// but are unreachable, like the cards.
fn load_judge(
    content_dir: &Path,
    private_dir: Option<&Path>,
    cards: &[(Card, Flags)],
    errs: &mut Vec<String>,
) -> Result<HashMap<(String, String), String>, LoadError> {
    let mut wanted: HashSet<(String, String)> = HashSet::new();
    for (card, _) in cards {
        let problems = card
            .interview
            .as_ref()
            .and_then(|i| i.coding.as_ref())
            .map_or(&[][..], |c| &c.problems[..]);
        let mut seen = HashSet::new();
        for p in problems {
            let Some(slug) = &p.slug else { continue };
            if !p.self_made {
                errs.push(format!(
                    "{}: problem {slug}: only self-made problems have a slug (a hidden test)",
                    card.id
                ));
            } else if !seen.insert(slug.clone()) {
                errs.push(format!("{}: duplicate problem slug {slug}", card.id));
            } else {
                wanted.insert((card.id.clone(), slug.clone()));
            }
        }
    }
    let mut out = HashMap::new();
    let roots = std::iter::once((content_dir, ""))
        .chain(private_dir.map(|d| (d, "private:")))
        .map(|(d, tag)| (d.join("judge"), tag));
    for (root, tag) in roots {
        if !root.is_dir() {
            continue;
        }
        for dir in sorted_entries(&root)? {
            let card = file_name(&dir);
            if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
                errs.push(format!("{tag}judge/{card}: expected a card directory"));
                continue;
            }
            for file in sorted_entries(&dir)? {
                let name = file_name(&file);
                let rel = format!("{tag}judge/{card}/{name}");
                let Some(slug) = name.strip_suffix("_test.py") else {
                    errs.push(format!("{rel}: only <slug>_test.py files belong here"));
                    continue;
                };
                let key = (card.clone(), slug.to_owned());
                if !wanted.contains(&key) {
                    errs.push(format!(
                        "{rel}: no self-made problem with slug {slug} on card {card}"
                    ));
                    continue;
                }
                if out.contains_key(&key) {
                    errs.push(format!("{rel}: this problem already has a hidden test"));
                    continue;
                }
                // `read` refuses symlinks and files over the content size limit.
                let text = read(&file)?;
                if text.len() > MAX_JUDGE_TEST_BYTES {
                    errs.push(format!(
                        "{rel}: hidden test over {MAX_JUDGE_TEST_BYTES} bytes (the judge request limit)"
                    ));
                    continue;
                }
                out.insert(key, text);
            }
        }
    }
    let mut missing: Vec<_> = wanted.iter().filter(|k| !out.contains_key(*k)).collect();
    missing.sort();
    for (card, slug) in missing {
        errs.push(format!(
            "{card}: problem {slug} has a slug but no judge/{card}/{slug}_test.py"
        ));
    }
    Ok(out)
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>, LoadError> {
    let io_err = |source| LoadError::Io {
        path: dir.to_path_buf(),
        source,
    };
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(io_err)?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()
        .map_err(io_err)?;
    v.sort();
    Ok(v)
}

/// The interview scope manifest (CONTRACT §3.6): `interview/bigtech-2027.json` next to the lecture
/// manifest. Same rules as `ingest check`. Missing means no interview track; any card with
/// `scopeRefs` then fails (fail closed).
fn load_interview(
    manifest: &Path,
    topics: &[TopicFront],
    errs: &mut Vec<String>,
) -> Result<InterviewScope, LoadError> {
    let Some(path) = manifest
        .parent()
        .map(|p| p.join("interview").join(INTERVIEW_MANIFEST))
    else {
        return Ok(InterviewScope::default());
    };
    if !path.is_file() {
        return Ok(InterviewScope::default());
    }
    let scope: InterviewScope = match serde_json::from_str(&read(&path)?) {
        Ok(s) => s,
        Err(e) => {
            errs.push(format!("interview/{INTERVIEW_MANIFEST}: {e}"));
            return Ok(InterviewScope::default());
        }
    };
    let mut seen = HashSet::new();
    for d in &scope.domains {
        for t in &d.card_topics {
            if !topics.iter().any(|x| &x.id == t) {
                errs.push(format!(
                    "interview/{INTERVIEW_MANIFEST}: domain {} cardTopic {t} is not a topic",
                    d.id
                ));
            }
        }
        for t in &d.topics {
            if !seen.insert(t.id.clone()) {
                errs.push(format!(
                    "interview/{INTERVIEW_MANIFEST}: duplicate scope topic {}",
                    t.id
                ));
            }
        }
    }
    Ok(scope)
}

/// Interview design cases need these headings under `## 해설`, in this order (CONTRACT §3.6).
const DESIGN_SECTIONS: [&str; 5] = [
    "### 요구사항",
    "### 추정",
    "### 설계",
    "### 병목",
    "### 트레이드오프",
];

/// The interview part of a card with `scopeRefs`, checked like `ingest check` (CONTRACT §3.6).
fn interview_of(
    rel: &str,
    q: &QuestionFront,
    explanation: Option<&str>,
    scope: &InterviewScope,
    errs: &mut Vec<String>,
) -> Option<Interview> {
    let first = q.scope_refs.first()?;
    let find = |id: &str| {
        scope
            .domains
            .iter()
            .find_map(|d| d.topics.iter().find(|t| t.id == id).map(|t| (d, t)))
    };
    let before = errs.len();
    for r in &q.scope_refs {
        if find(r).is_none() {
            errs.push(format!("{rel}: scopeRef {r} not in {INTERVIEW_MANIFEST}"));
        }
    }
    let (domain, topic) = find(first)?;
    if !domain.card_topics.contains(&q.topic_id) {
        errs.push(format!(
            "{rel}: topic {} is not a {} topic",
            q.topic_id, domain.id
        ));
    }
    match explanation {
        None => errs.push(format!(
            "{rel}: interview card needs a '## 해설' section (the deep answer)"
        )),
        Some(e) if topic.template.as_deref() == Some("design") && q.card_type == CardType::Open => {
            let lines: Vec<&str> = e.lines().map(str::trim_end).collect();
            let at: Vec<Option<usize>> = DESIGN_SECTIONS
                .iter()
                .map(|h| lines.iter().position(|l| l == h))
                .collect();
            let missing: Vec<&str> = DESIGN_SECTIONS
                .iter()
                .zip(&at)
                .filter(|(_, a)| a.is_none())
                .map(|(h, _)| *h)
                .collect();
            if !missing.is_empty() {
                errs.push(format!(
                    "{rel}: design case needs {} under '## 해설'",
                    missing.join(", ")
                ));
            } else if !at.is_sorted() {
                errs.push(format!(
                    "{rel}: design case sections must be in this order: {}",
                    DESIGN_SECTIONS.join(", ")
                ));
            }
        }
        Some(_) => {}
    }
    match (
        topic.template.as_deref() == Some("pattern"),
        q.coding.is_some(),
    ) {
        (false, true) => errs.push(format!(
            "{rel}: coding block goes with coding-pattern scope topics only"
        )),
        (true, false) => errs.push(format!(
            "{rel}: coding-pattern topic {first} needs a coding block"
        )),
        _ => {}
    }
    if errs.len() != before {
        return None;
    }
    Some(Interview {
        scope_refs: q.scope_refs.clone(),
        domain: domain.id.clone(),
        core_answer_ko: q.core_answer_ko.clone().unwrap_or_default(),
        pitfalls: q.pitfalls.clone().unwrap_or_default(),
        references: q.references.clone().unwrap_or_default(),
        coding: q.coding.clone(),
        template: topic.template.clone(),
    })
}

/// Public `questions/` then the private overlay's (`rel` prefixed `private:`), each tagged.
fn question_docs(
    content_dir: &Path,
    private_dir: Option<&Path>,
    errs: &mut Vec<String>,
) -> Result<Vec<(Doc, bool)>, LoadError> {
    let mut out: Vec<(Doc, bool)> = docs(content_dir, "questions", errs)?
        .into_iter()
        .map(|d| (d, false))
        .collect();
    if let Some(dir) = private_dir.filter(|d| d.join("questions").is_dir()) {
        for mut d in docs(dir, "questions", errs)? {
            d.rel = format!("private:{}", d.rel);
            out.push((d, true));
        }
    }
    Ok(out)
}

/// [`PRIVATE_LICENSES`] sources belong to the private overlay and only there.
fn overlay_license_error(
    rel: &str,
    private: bool,
    source_id: &str,
    sources: &HashMap<String, Source>,
) -> Option<String> {
    let src = sources.get(source_id)?;
    match (private, PRIVATE_LICENSES.contains(&src.license.as_str())) {
        (true, false) => Some(format!(
            "{rel}: private overlay cards must cite a {} source",
            PRIVATE_LICENSES.join(" or ")
        )),
        (false, true) => Some(format!(
            "{rel}: {} source {} must not be used in public content/",
            src.license, src.id
        )),
        _ => None,
    }
}

/// CONTRACT §3.5, same rules as `ingest check` `past_exam_errors`.
fn past_exam_errors(rel: &str, q: &QuestionFront, past_source: bool, errs: &mut Vec<String>) {
    let Some(pe) = &q.past_exam else {
        if past_source {
            errs.push(format!("{rel}: past-exam source and pastExam go together"));
        }
        return;
    };
    if !past_source {
        errs.push(format!("{rel}: past-exam source and pastExam go together"));
        return;
    }
    let answers: std::collections::BTreeSet<usize> =
        pe.refs.iter().filter_map(|r| r.answer_index).collect();
    let n = q.choices.as_ref().map_or(0, Vec::len);
    for a in answers.iter().filter(|&&a| a >= n) {
        errs.push(format!(
            "{rel}: pastExam ref answerIndex {a} is out of range"
        ));
    }
    let disputed = answers.len() > 1 || answers.iter().any(|&a| Some(a) != q.answer_index);
    let resolved = pe
        .resolution
        .as_deref()
        .is_some_and(|r| !r.trim().is_empty());
    if disputed && !resolved {
        errs.push(format!(
            "{rel}: pastExam refs answer {answers:?} but answerIndex is {:?}; needs resolution",
            q.answer_index
        ));
    }
}

/// Validate against `$defs/<name>`, then deserialize into the typed view.
fn typed<T: DeserializeOwned>(
    value: Value,
    validator: &jsonschema::Validator,
    at: &str,
    errs: &mut Vec<String>,
) -> Option<T> {
    let v = violations(validator, &value);
    if !v.is_empty() {
        errs.extend(v.into_iter().map(|m| format!("{at}: {m}")));
        return None;
    }
    serde_json::from_value(value)
        .map_err(|e| errs.push(format!("{at}: {e}")))
        .ok()
}

fn yaml_list(path: &Path, errs: &mut Vec<String>) -> Result<Vec<Value>, LoadError> {
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    match serde_yaml_ng::from_str::<Vec<Value>>(&read(path)?) {
        Ok(items) => Ok(items),
        Err(e) => {
            errs.push(format!("{name}: {e}"));
            Ok(Vec::new())
        }
    }
}

fn load_sources(
    path: &Path,
    schemas: &Schemas,
    errs: &mut Vec<String>,
) -> Result<HashMap<String, Source>, LoadError> {
    let mut out = HashMap::new();
    for (i, item) in yaml_list(path, errs)?.into_iter().enumerate() {
        let at = format!("sources.yaml [{i}]");
        if let Some(s) = typed::<Source>(item, &schemas.source, &at, errs) {
            if out.contains_key(&s.id) {
                errs.push(format!("{at}: duplicate id {}", s.id));
            } else {
                out.insert(s.id.clone(), s);
            }
        }
    }
    Ok(out)
}

fn load_topics(
    path: &Path,
    schemas: &Schemas,
    errs: &mut Vec<String>,
) -> Result<Vec<TopicFront>, LoadError> {
    let mut out: Vec<TopicFront> = Vec::new();
    for (i, item) in yaml_list(path, errs)?.into_iter().enumerate() {
        let at = format!("topics.yaml [{i}]");
        if let Some(t) = typed::<TopicFront>(item, &schemas.topic, &at, errs) {
            if out.iter().any(|o| o.id == t.id) {
                errs.push(format!("{at}: duplicate id {}", t.id));
            } else {
                out.push(t);
            }
        }
    }
    for t in &out {
        if let Some(p) = &t.parent_id
            && !out.iter().any(|o| &o.id == p)
        {
            errs.push(format!("topics.yaml {}: unknown parentId {p}", t.id));
        }
    }
    Ok(out)
}

/// For each topic: itself, then its ancestors. A parent cycle is an error.
fn topic_paths(topics: &[TopicFront], errs: &mut Vec<String>) -> HashMap<String, Vec<String>> {
    let parent: HashMap<&str, Option<&str>> = topics
        .iter()
        .map(|t| (t.id.as_str(), t.parent_id.as_deref()))
        .collect();
    let mut out = HashMap::new();
    for t in topics {
        let mut path = vec![t.id.clone()];
        let mut cur = t.parent_id.as_deref();
        while let Some(p) = cur {
            if path.iter().any(|x| x == p) {
                errs.push(format!("topics.yaml {}: parentId cycle through {p}", t.id));
                break;
            }
            path.push(p.to_owned());
            cur = parent.get(p).copied().flatten();
        }
        out.insert(t.id.clone(), path);
    }
    out
}

#[derive(Deserialize)]
struct ManifestPlaylist {
    videos: HashMap<String, ManifestVideo>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestVideo {
    lecture_id: Option<String>,
    #[serde(default)]
    segments: Vec<ManifestSegment>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestSegment {
    id: String,
    start_sec: u64,
}

/// An exam standard: its spec and the 세세항목 refs (`s.i.d.x` → 주요항목 topic id).
pub(crate) struct Exam {
    pub track: TrackSpec,
    pub spec: Option<ExamSpec>,
    pub refs: HashMap<String, String>,
    /// 주요항목 topicIds marked `volatile` (amended laws, standards): cards need basis and asOf.
    pub volatile: HashSet<String>,
}

#[derive(Deserialize)]
struct ExamManifest {
    standard: String,
    #[serde(rename = "examSpec", default)]
    exam_spec: Option<Value>,
    #[serde(rename = "trackSpec", default)]
    track_spec: Option<Value>,
    subjects: Vec<ExamSubject>,
}

#[derive(Deserialize)]
struct ExamSubject {
    no: u32,
    items: Vec<ExamItem>,
}

#[derive(Deserialize)]
struct ExamItem {
    no: u32,
    #[serde(rename = "topicId")]
    topic_id: String,
    #[serde(default)]
    volatile: bool,
    details: Vec<ExamDetail>,
}

#[derive(Deserialize)]
struct ExamDetail {
    no: u32,
    subs: Vec<ExamSub>,
}

#[derive(Deserialize)]
struct ExamSub {
    no: u32,
}

/// `exams/*.json` next to the lecture manifest (`pipeline/manifests/exams/`). Same rules as
/// `ingest check`: the examSpec must match the schema and its root topic must exist. A
/// missing directory means no exam tracks; any exam card then fails (fail closed).
fn load_exams(
    manifest: &Path,
    schemas: &Schemas,
    topics: &[TopicFront],
    errs: &mut Vec<String>,
) -> Result<HashMap<String, Exam>, LoadError> {
    let mut out = HashMap::new();
    let Some(dir) = manifest.parent().map(|p| p.join("exams")) else {
        return Ok(out);
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return Ok(out);
    };
    let mut paths: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let m: ExamManifest = match serde_json::from_str(&read(&path)?) {
            Ok(m) => m,
            Err(e) => {
                errs.push(format!("exams/{name}: {e}"));
                continue;
            }
        };
        if path.file_stem().and_then(|s| s.to_str()) != Some(m.standard.as_str()) {
            errs.push(format!(
                "exams/{name}: file name must be <standard>.json ({})",
                m.standard
            ));
            continue;
        }
        let (track, spec) = match (m.exam_spec, m.track_spec) {
            (Some(v), None) => {
                let Some(spec) = typed::<ExamSpec>(
                    v,
                    &schemas.exam_spec,
                    &format!("exams/{name} examSpec"),
                    errs,
                ) else {
                    continue;
                };
                let track = TrackSpec {
                    track: spec.track,
                    root_topic: spec.root_topic.clone(),
                    name: spec.name.clone(),
                    choice_count: spec.choice_count,
                };
                (track, Some(spec))
            }
            (None, Some(v)) => {
                let Some(track) = typed::<TrackSpec>(
                    v,
                    &schemas.track_spec,
                    &format!("exams/{name} trackSpec"),
                    errs,
                ) else {
                    continue;
                };
                (track, None)
            }
            _ => {
                errs.push(format!(
                    "exams/{name}: declare exactly one of examSpec and trackSpec"
                ));
                continue;
            }
        };
        if !topics.iter().any(|t| t.id == track.root_topic) {
            errs.push(format!(
                "exams/{name}: rootTopic {} is not a topic",
                track.root_topic
            ));
        }
        let (refs, volatile) = subject_index(&m.subjects);
        out.insert(
            m.standard,
            Exam {
                track,
                spec,
                refs,
                volatile,
            },
        );
    }
    check_track_roots(&out, errs);
    Ok(out)
}

/// 세세항목 ref `s.i.d.x` → 주요항목 topicId, and the `volatile` 주요항목 topicIds.
fn subject_index(subjects: &[ExamSubject]) -> (HashMap<String, String>, HashSet<String>) {
    let mut refs = HashMap::new();
    let mut volatile = HashSet::new();
    for s in subjects {
        for i in &s.items {
            if i.volatile {
                volatile.insert(i.topic_id.clone());
            }
            for d in &i.details {
                for x in &d.subs {
                    refs.insert(
                        format!("{}.{}.{}.{}", s.no, i.no, d.no, x.no),
                        i.topic_id.clone(),
                    );
                }
            }
        }
    }
    (refs, volatile)
}

/// `check_exam` takes each track's root topic from any one of its exams, so they must agree
/// (`ingest check` has the same rule).
fn check_track_roots(exams: &HashMap<String, Exam>, errs: &mut Vec<String>) {
    let mut roots: HashMap<_, &str> = HashMap::new();
    let mut stds: Vec<&String> = exams.keys().collect();
    stds.sort();
    for std in stds {
        let t = &exams[std].track;
        if let Some(r) = roots.insert(t.track, &t.root_topic)
            && r != t.root_topic
        {
            errs.push(format!(
                "exams/{std}.json: another exam of the same track has rootTopic {r}, this one {}",
                t.root_topic
            ));
        }
    }
}

/// Exam-track rules the schema cannot express (CONTRACT §3.2, same as `ingest check`).
fn check_exam(
    rel: &str,
    q: &QuestionFront,
    topic_paths: &HashMap<String, Vec<String>>,
    exams: &HashMap<String, Exam>,
    errs: &mut Vec<String>,
) {
    let path = topic_paths.get(&q.topic_id);
    let mut seen = HashSet::new();
    for e in exams.values() {
        let track = e.track.track;
        if !seen.insert(track) {
            continue;
        }
        let in_tree = path.is_some_and(|p| p.contains(&e.track.root_topic));
        if q.roles.contains(&track) != in_tree {
            errs.push(format!(
                "{rel}: role {} and a topic under {} go together",
                serde_json::to_value(track)
                    .unwrap_or_default()
                    .as_str()
                    .unwrap_or("?"),
                e.track.root_topic
            ));
        }
    }
    for std in &q.exam_standards {
        let Some(e) = exams.get(std) else {
            errs.push(format!("{rel}: no exam manifest for {std}"));
            continue;
        };
        if e.volatile.contains(&q.topic_id) && (q.basis.is_none() || q.as_of.is_none()) {
            errs.push(format!(
                "{rel}: topic {} is amended over time; needs basis and asOf",
                q.topic_id
            ));
        }
        if !q.roles.contains(&e.track.track) {
            errs.push(format!(
                "{rel}: examStandard {std} belongs to another track"
            ));
        }
        if q.card_type == CardType::Mcq
            && q.choices.as_ref().map_or(0, Vec::len) != e.track.choice_count
        {
            errs.push(format!(
                "{rel}: {std} mcq needs exactly {} choices",
                e.track.choice_count
            ));
        }
        for r in &q.syllabus_refs {
            if !e.refs.contains_key(r) {
                errs.push(format!("{rel}: syllabusRef {r} not in {std}"));
            }
        }
    }
}

/// Segment id → lecture/video/start. The manifest is the source of truth for ids
/// (CONTRACT §3.1).
fn load_manifest(
    path: &Path,
    errs: &mut Vec<String>,
) -> Result<HashMap<String, SegmentRef>, LoadError> {
    let playlists: HashMap<String, ManifestPlaylist> = match serde_json::from_str(&read(path)?) {
        Ok(p) => p,
        Err(e) => {
            errs.push(format!("videos.json: {e}"));
            return Ok(HashMap::new());
        }
    };
    let mut out = HashMap::new();
    for pl in playlists.into_values() {
        for (video_id, v) in pl.videos {
            let Some(lecture_id) = v.lecture_id else {
                continue;
            };
            for s in v.segments {
                let seg = SegmentRef {
                    id: s.id.clone(),
                    lecture_id: lecture_id.clone(),
                    video_id: video_id.clone(),
                    start_sec: s.start_sec,
                };
                if out.insert(s.id.clone(), seg).is_some() {
                    errs.push(format!("videos.json: duplicate segment id {}", s.id));
                }
            }
        }
    }
    Ok(out)
}

struct Doc {
    rel: String,
    stem: String,
    front: Value,
    body: String,
}

impl Doc {
    fn typed<T: DeserializeOwned>(
        &self,
        validator: &jsonschema::Validator,
        errs: &mut Vec<String>,
    ) -> Option<T> {
        typed(self.front.clone(), validator, &self.rel, errs)
    }
}

/// Every `*.md` under `content/<kind>/`, sorted. Symlinks are rejected so the loader cannot
/// be pointed at files outside `content/`.
fn docs(content_dir: &Path, kind: &str, errs: &mut Vec<String>) -> Result<Vec<Doc>, LoadError> {
    let mut paths = Vec::new();
    walk(&content_dir.join(kind), &mut paths, errs)?;
    paths.sort();
    let mut out = Vec::new();
    for path in paths {
        let rel = path
            .strip_prefix(content_dir)
            .unwrap_or(&path)
            .display()
            .to_string();
        let stem = path
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let text = read(&path)?;
        match split_front(&text) {
            Ok((front, body)) => out.push(Doc {
                rel,
                stem,
                front,
                body,
            }),
            Err(e) => errs.push(format!("{rel}: {e}")),
        }
    }
    Ok(out)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, errs: &mut Vec<String>) -> Result<(), LoadError> {
    let io_err = |source| LoadError::Io {
        path: dir.to_owned(),
        source,
    };
    // Entries are checked below; this catches `notes/` or `questions/` itself being a link.
    if fs::symlink_metadata(dir)
        .map_err(io_err)?
        .file_type()
        .is_symlink()
    {
        errs.push(format!(
            "{}: symlinks are not allowed in content/",
            dir.display()
        ));
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(io_err)? {
        let entry = entry.map_err(io_err)?;
        let path = entry.path();
        let ft = entry.file_type().map_err(io_err)?;
        if ft.is_symlink() {
            errs.push(format!(
                "{}: symlinks are not allowed in content/",
                path.display()
            ));
        } else if ft.is_dir() {
            walk(&path, out, errs)?;
        } else if ft.is_file() && path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

/// `---\n<yaml>\n---\n<body>`. The body is trimmed like `check.py` does.
pub(crate) fn split_front(text: &str) -> Result<(Value, String), String> {
    let rest = text.strip_prefix("---\n").ok_or("missing frontmatter")?;
    let (yaml, body) = if let Some(body) = rest.strip_prefix("---\n") {
        ("", body)
    } else {
        let end = rest.find("\n---\n").ok_or("unterminated frontmatter")?;
        (&rest[..end], &rest[end + 5..])
    };
    let front: Value = if yaml.trim().is_empty() {
        Value::Object(serde_json::Map::new())
    } else {
        serde_yaml_ng::from_str(yaml).map_err(|e| format!("frontmatter: {e}"))?
    };
    Ok((front, body.trim().to_owned()))
}

/// Split a question body into the `## 문제` and `## 해설` sections. The explanation runs to
/// the end of the body; it may contain its own `##` headings (verbatim sources do).
pub(crate) fn sections(body: &str) -> Result<(String, Option<String>), String> {
    let (first, rest) = body.split_once('\n').unwrap_or((body, ""));
    if first.trim_end() != "## 문제" {
        return Err("body must start with a '## 문제' line".into());
    }
    let mut prompt_end = rest.len();
    let mut explanation = None;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "## 해설" {
            prompt_end = offset;
            explanation = Some(rest[offset + line.len()..].trim().to_owned());
            break;
        }
        offset += line.len();
    }
    Ok((rest[..prompt_end].trim().to_owned(), explanation))
}

/// What a document may refer to.
struct Known<'a> {
    sources: &'a HashMap<String, Source>,
    topics: &'a [TopicFront],
}

/// Where a validated card came from and whether it is exposed.
#[derive(Clone, Copy)]
struct Flags {
    hidden: bool,
    private: bool,
}

/// `reviewTarget.cardId` must name another concept card (same rule as `ingest check`).
/// Resolved against every validated card so a target that is only hidden is reported as
/// hidden, not missing; an exposed card may not point at a hidden one (it would link to a 404),
/// and a public card may not point at a private overlay card (missing wherever the overlay is).
fn check_card_targets(cards: &[(Card, Flags)], errs: &mut Vec<String>) {
    let concept: HashMap<&str, (bool, Flags)> = cards
        .iter()
        .map(|(c, f)| (c.id.as_str(), (c.card_type == CardType::Concept, *f)))
        .collect();
    for (c, Flags { hidden, private }) in cards {
        let Some(t) = c.review_target.card_id.as_deref() else {
            continue;
        };
        match concept.get(t) {
            None => errs.push(format!("{}: reviewTarget.cardId {t} not found", c.id)),
            Some((false, _)) => errs.push(format!(
                "{}: reviewTarget.cardId {t} must be another concept card",
                c.id
            )),
            Some(_) if t == c.id => errs.push(format!(
                "{}: reviewTarget.cardId {t} must be another concept card",
                c.id
            )),
            Some((true, f)) if f.hidden && !hidden => {
                errs.push(format!("{}: reviewTarget.cardId {t} is hidden", c.id));
            }
            Some((true, f)) if f.private && !private => {
                errs.push(format!(
                    "{}: public card may not target private overlay card {t}",
                    c.id
                ));
            }
            Some(_) => {}
        }
    }
}

fn check_common(
    doc: &Doc,
    id: &str,
    source_id: &str,
    topic_id: &str,
    segment_id: Option<&str>,
    known: &Known<'_>,
    errs: &mut Vec<String>,
) {
    let Known { sources, topics } = *known;
    let rel = &doc.rel;
    if doc.stem != id {
        errs.push(format!("{rel}: file name must equal id ({id})"));
    }
    if !topics.iter().any(|t| t.id == topic_id) {
        errs.push(format!("{rel}: unknown topicId {topic_id}"));
    }
    match sources.get(source_id) {
        None => errs.push(format!("{rel}: unknown sourceId {source_id}")),
        Some(s)
            if s.reuse == Reuse::LinkOnly && doc.body.chars().count() > LINK_ONLY_BODY_LIMIT =>
        {
            errs.push(format!(
                "{rel}: source {source_id} is link_only; body {} chars > {LINK_ONLY_BODY_LIMIT}",
                doc.body.chars().count()
            ));
        }
        // Same as check.py: a summary_link file needs a lecture segment to run the
        // transcript copy check against. Notes have none, so they cannot use such a source.
        Some(s) if s.reuse == Reuse::SummaryLink && segment_id.is_none() => {
            errs.push(format!(
                "{rel}: source {source_id} is summary_link; needs reviewTarget.segmentId"
            ));
        }
        Some(_) => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn build_card(
    doc: &Doc,
    q: QuestionFront,
    sources: &HashMap<String, Source>,
    notes: &HashMap<String, NoteFront>,
    segments: &HashMap<String, SegmentRef>,
    topic_paths: &HashMap<String, Vec<String>>,
    scope: &InterviewScope,
    errs: &mut Vec<String>,
) -> Option<Card> {
    let rel = &doc.rel;
    let (prompt_md, explanation_md) = sections(&doc.body)
        .map_err(|e| errs.push(format!("{rel}: {e}")))
        .ok()?;
    let interview = interview_of(rel, &q, explanation_md.as_deref(), scope, errs);
    if q.card_type == CardType::Concept && explanation_md.is_none() {
        errs.push(format!("{rel}: concept question needs a '## 해설' section"));
    }
    if q.card_type == CardType::Mcq && explanation_md.is_none() {
        errs.push(format!(
            "{rel}: mcq question needs a '## 해설' section (shown only after the answer)"
        ));
    }

    let note = q.review_target.note_id.as_ref().and_then(|n| {
        let found = notes.get(n);
        if found.is_none() {
            errs.push(format!("{rel}: reviewTarget.noteId {n} not found"));
        }
        found
    });
    let segment = q.review_target.segment_id.as_ref().and_then(|s| {
        let found = segments.get(s).cloned();
        if found.is_none() {
            errs.push(format!("{rel}: reviewTarget.segmentId {s} not in manifest"));
        }
        found
    });
    let source = sources.get(&q.source_id)?;

    if let (Some(choices), Some(i)) = (&q.choices, q.answer_index)
        && i >= choices.len()
    {
        errs.push(format!(
            "{rel}: answerIndex {i} out of range for {} choices",
            choices.len()
        ));
    }
    if let Some(fus) = &q.follow_ups {
        let mut orders: Vec<u8> = fus.iter().map(|f| f.order).collect();
        orders.sort_unstable();
        if orders != [1, 2, 3] {
            errs.push(format!(
                "{rel}: followUps orders must be 1, 2, 3 once each (got {orders:?})"
            ));
        }
        for f in fus {
            let want = format!("{}-f{}", q.id, f.order);
            if f.id != want {
                errs.push(format!("{rel}: followUp id {} must be {want}", f.id));
            }
        }
    }

    // The original link: the note's page, else the lecture at the segment, else the source.
    let url = match (note, &segment) {
        (Some(n), _) => n.canonical_url.clone(),
        (None, Some(s)) => format!(
            "https://www.youtube.com/watch?v={}&t={}s",
            s.video_id, s.start_sec
        ),
        (None, None) => source.url.clone(),
    };
    let mut follow_ups = q.follow_ups;
    if let Some(f) = &mut follow_ups {
        f.sort_by_key(|f| f.order);
    }
    Some(Card {
        topic_path: topic_paths.get(&q.topic_id).cloned().unwrap_or_default(),
        interview,
        attribution: Attribution {
            source_id: source.id.clone(),
            license: source.license.clone(),
            reuse: source.reuse,
            attribution: source.attribution.clone(),
            url,
        },
        review_target: ReviewTarget {
            note_id: q.review_target.note_id,
            segment,
            card_id: q.review_target.card_id,
        },
        id: q.id,
        topic_id: q.topic_id,
        source_id: q.source_id,
        card_type: q.card_type,
        difficulty: q.difficulty,
        roles: q.roles,
        status: q.status,
        prompt_md,
        explanation_md,
        choices: q.choices,
        answer_index: q.answer_index,
        rubric: q.rubric,
        exam_standards: q.exam_standards,
        follow_ups,
    })
}

fn topic_views(topics: &[TopicFront], cards: &[Card]) -> Vec<Topic> {
    topics
        .iter()
        .map(|t| {
            let mut counts = TypeCounts::default();
            for c in cards.iter().filter(|c| c.topic_path.contains(&t.id)) {
                if c.card_type.is_quiz() {
                    counts.quiz += 1;
                } else {
                    counts.concept += 1;
                }
            }
            Topic {
                id: t.id.clone(),
                name: t.name.clone(),
                parent_id: t.parent_id.clone(),
                roles: t.roles.clone(),
                card_counts: counts,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_frontmatter_and_trims_body() {
        let (front, body) = split_front("---\nid: a\n---\n\n## 문제\n\nQ\n").unwrap();
        assert_eq!(front["id"], "a");
        assert_eq!(body, "## 문제\n\nQ");
    }

    #[test]
    fn rejects_missing_or_unterminated_frontmatter() {
        assert!(split_front("id: a\n").is_err());
        assert!(split_front("---\nid: a\n").is_err());
    }

    #[test]
    fn bare_dates_stay_strings() {
        let (front, _) = split_front("---\nat: 2026-11-15\n---\nx").unwrap();
        assert_eq!(front["at"], "2026-11-15");
    }

    #[test]
    fn explanation_keeps_its_own_h2_headings() {
        let (p, e) = sections("## 문제\n\nQ?\n\n## 해설\n\nA\n\n## TCP\n\nmore").unwrap();
        assert_eq!(p, "Q?");
        assert_eq!(e.as_deref(), Some("A\n\n## TCP\n\nmore"));
    }

    #[test]
    fn open_question_has_no_explanation() {
        let (p, e) = sections("## 문제\n\nWhy?").unwrap();
        assert_eq!((p.as_str(), e), ("Why?", None));
    }

    #[test]
    fn h3_is_not_the_explanation_heading() {
        let (_, e) = sections("## 문제\n\nQ\n### 해설\nnot it").unwrap();
        assert!(e.is_none());
    }

    #[test]
    fn body_must_start_with_prompt_heading() {
        assert!(sections("## 해설\n\nA").is_err());
        assert!(sections("## 문제점\n\nQ").is_err());
        assert!(sections("## 문제").is_ok_and(|(p, e)| p.is_empty() && e.is_none()));
    }
}
