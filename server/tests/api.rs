//! Integration tests: the real `content/` through the HTTP router, plus fixture content for
//! follow-ups and for the ways content can be invalid.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use study_server::content::{self, LoadError, Store};
use tower::ServiceExt;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn real_store() -> Store {
    let r = repo();
    content::load(
        &r.join("content"),
        &r.join("pipeline/manifests/videos.json"),
    )
    .unwrap()
}

/// Content routes do not touch the review DB; an in-memory one is enough.
fn router(store: Store) -> axum::Router {
    let review = study_server::review::Review::new(
        study_server::review::Db::open_in_memory().unwrap(),
        20,
        chrono::FixedOffset::east_opt(9 * 3600).unwrap(),
        None,
        Arc::new(chrono::Utc::now),
    );
    study_server::api::router(Arc::new(store), Arc::new(review))
}

async fn get(store: Store, uri: &str) -> (StatusCode, Value) {
    let res = router(store)
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// `type:` of every question file that is not hidden, read independently of the loader.
fn types_on_disk() -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<String>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "md") {
                let text = fs::read_to_string(&p).unwrap();
                // Frontmatter only: a body line may start with `hidden:` or `type: ` too.
                let front = text
                    .strip_prefix("---\n")
                    .and_then(|s| s.split_once("\n---"))
                    .map_or(text.as_str(), |(f, _)| f);
                if front.lines().any(|l| l.starts_with("hidden:")) {
                    continue; // left out of the store (CONTRACT §3)
                }
                let t = front
                    .lines()
                    .find_map(|l| l.strip_prefix("type: "))
                    .unwrap();
                out.push(t.trim().to_owned());
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo().join("content/questions"), &mut out);
    out
}

// ---------- real content ----------

#[test]
fn real_content_loads_every_card_and_splits_concept_from_quiz() {
    let store = real_store();
    let disk = types_on_disk();
    assert!(!disk.is_empty());
    assert_eq!(store.cards().len(), disk.len());
    let concept_on_disk = disk.iter().filter(|t| *t == "concept").count();
    let concept = store
        .cards()
        .iter()
        .filter(|c| !c.card_type.is_quiz())
        .count();
    assert_eq!(concept, concept_on_disk);
    assert_eq!(store.cards().len() - concept, disk.len() - concept_on_disk);
}

#[test]
fn real_concept_and_mcq_cards_have_explanations_and_open_cards_do_not() {
    // mcq explanations stay server side until an answer is submitted (CONTRACT §3.2).
    // Interview open cards need a '## 해설' too (CONTRACT §3.6).
    for c in real_store().cards() {
        if c.card_type == study_server::content::model::CardType::Open && c.interview.is_none() {
            assert!(c.explanation_md.is_none(), "{}", c.id);
        } else {
            assert!(
                c.explanation_md.as_deref().is_some_and(|e| !e.is_empty()),
                "{}",
                c.id
            );
        }
        assert!(!c.prompt_md.is_empty(), "{}", c.id);
    }
}

#[test]
fn real_follow_ups_are_linked_to_their_card() {
    // Follow-ups are optional (CONTRACT §3); whatever exists must be exactly 3, ordered,
    // and carry `<cardId>-f<order>` ids.
    for c in real_store().cards() {
        if let Some(f) = &c.follow_ups {
            let ids: Vec<_> = f.iter().map(|f| f.id.clone()).collect();
            assert_eq!(
                ids,
                (1..=3)
                    .map(|o| format!("{}-f{o}", c.id))
                    .collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn real_open_rubrics_are_on_the_ten_point_scale() {
    for c in real_store().cards().iter().filter(|c| c.rubric.is_some()) {
        let total: u32 = c
            .rubric
            .as_ref()
            .unwrap()
            .criteria
            .iter()
            .map(|x| x.points)
            .sum();
        assert_eq!(total, 10, "{}", c.id);
    }
}

#[tokio::test]
async fn health_reports_card_count() {
    let store = real_store();
    let n = store.cards().len();
    let (s, v) = get(store, "/api/health").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["status"], "ok");
    assert_eq!(v["cards"], n);
}

#[tokio::test]
async fn type_filter_partitions_the_cards() {
    let disk = types_on_disk();
    let (_, all) = get(real_store(), "/api/cards").await;
    let (_, concept) = get(real_store(), "/api/cards?type=concept").await;
    let (_, quiz) = get(real_store(), "/api/cards?type=quiz").await;
    let (_, open) = get(real_store(), "/api/cards?type=open").await;
    assert_eq!(all["total"], disk.len());
    assert_eq!(
        concept["total"],
        disk.iter().filter(|t| *t == "concept").count()
    );
    assert_eq!(
        concept["total"].as_u64().unwrap() + quiz["total"].as_u64().unwrap(),
        all["total"].as_u64().unwrap()
    );
    assert!(
        quiz["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["type"] != "concept")
    );
    assert_eq!(open["total"], disk.iter().filter(|t| *t == "open").count());
}

#[tokio::test]
async fn category_filter_includes_child_topics() {
    let (_, parent) = get(real_store(), "/api/cards?topic=cs-core&limit=200").await;
    let (_, child) = get(real_store(), "/api/cards?topic=algorithm").await;
    assert!(parent["total"].as_u64().unwrap() > child["total"].as_u64().unwrap());
    assert!(
        child["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["topicId"] == "algorithm")
    );
}

#[tokio::test]
async fn source_and_difficulty_filters_and_paging() {
    let (_, v) = get(
        real_store(),
        "/api/cards?source=jbee-interview-beginner&limit=5&offset=5",
    )
    .await;
    let items = v["items"].as_array().unwrap();
    assert!(
        items.len() <= 5
            && items
                .iter()
                .all(|i| i["sourceId"] == "jbee-interview-beginner")
    );
    assert_eq!(
        (v["limit"].as_u64(), v["offset"].as_u64()),
        (Some(5), Some(5))
    );
    let (_, v) = get(real_store(), "/api/cards?difficulty=basic&limit=200").await;
    assert!(
        v["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["difficulty"] == "basic")
    );
}

#[tokio::test]
async fn open_card_detail_resolves_the_lecture_segment() {
    let (s, v) = get(real_store(), "/api/cards/cs329z-2026au-l01-q01").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["type"], "open");
    assert_eq!(
        v["reviewTarget"]["segment"]["lectureId"],
        "cs329z-2026au-l01"
    );
    assert!(v["modelAnswerKo"].is_string());
    assert!(v.get("rubric").is_none(), "rubric stays server side");
    let a = &v["attribution"];
    assert_eq!(a["license"], "YouTube-Standard");
    assert!(
        a["url"]
            .as_str()
            .unwrap()
            .starts_with("https://www.youtube.com/watch?v=")
    );
}

#[tokio::test]
async fn concept_card_detail_has_explanation_and_note_link() {
    let (s, v) = get(real_store(), "/api/cards/jbee-algo-001").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["type"], "concept");
    assert!(v["explanationMd"].as_str().unwrap().contains("Bubble Sort"));
    assert_eq!(v["reviewTarget"]["noteId"], "jbee-algo-index");
    assert_eq!(v["attribution"]["license"], "MIT");
    assert!(
        v["attribution"]["url"]
            .as_str()
            .unwrap()
            .starts_with("https://github.com/jbee37142/")
    );
}

#[tokio::test]
async fn errors_use_the_contract_shape() {
    for (uri, status, code) in [
        (
            "/api/cards/no-such-card",
            StatusCode::NOT_FOUND,
            "CARD_NOT_FOUND",
        ),
        (
            "/api/cards/..%2F..%2Fetc%2Fpasswd",
            StatusCode::BAD_REQUEST,
            "INVALID_ID",
        ),
        ("/api/cards/Upper", StatusCode::BAD_REQUEST, "INVALID_ID"),
        (
            "/api/cards?type=essay",
            StatusCode::BAD_REQUEST,
            "INVALID_QUERY",
        ),
        (
            "/api/cards?unknown=1",
            StatusCode::BAD_REQUEST,
            "INVALID_QUERY",
        ),
        (
            "/api/cards?limit=201",
            StatusCode::BAD_REQUEST,
            "INVALID_QUERY",
        ),
        (
            "/api/cards?topic=no-such-topic",
            StatusCode::BAD_REQUEST,
            "INVALID_QUERY",
        ),
        ("/api/nothing", StatusCode::NOT_FOUND, "NOT_FOUND"),
    ] {
        let (s, v) = get(real_store(), uri).await;
        assert_eq!(s, status, "{uri}");
        assert_eq!(v["error"]["code"], code, "{uri}");
        assert!(v["error"]["message"].is_string(), "{uri}");
    }
}

#[tokio::test]
async fn topics_carry_weights_and_counts() {
    let (s, v) = get(real_store(), "/api/topics").await;
    assert_eq!(s, StatusCode::OK);
    let items = v["items"].as_array().unwrap();
    let core = items.iter().find(|t| t["id"] == "cs-core").unwrap();
    assert!(core["cardCounts"]["concept"].as_u64().unwrap() > 0);
    assert!(core["roles"]["mle"].is_number());
}

// ---------- fixture content ----------

const NOTE: &str = "---
id: n1
topicId: algorithm
sourceId: jbee-interview-beginner
title: t
canonicalUrl: https://github.com/jbee37142/Interview_Question_for_Beginner
roles: [mle]
status: draft
generation: { by: claude-code, model: test, at: 2026-11-26 }
---
- list
";

fn follow_up(card: &str, order: u8) -> String {
    format!(
        "- {{ id: {card}-f{order}, order: {order}, promptMd: 'p{order}', hintKo: h, rubricKeywords: [k], modelAnswerKo: a, maxScore: 10 }}\n"
    )
}

fn concept(id: &str, extra: &str) -> String {
    format!(
        "---
id: {id}
topicId: algorithm
sourceId: jbee-interview-beginner
type: concept
difficulty: basic
roles: [mle]
reviewTarget: {{ noteId: n1 }}
status: draft
generation: {{ by: claude-code, model: test, at: 2026-11-26 }}
{extra}---

## 문제

Q?

## 해설

A.
"
    )
}

/// A content dir with the real schema/sources/topics and the given question files.
fn fixture(name: &str, questions: &[(&str, String)]) -> PathBuf {
    // A fresh directory per run (under target/, which `cargo clean` removes).
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(dir.join("notes/algorithm")).unwrap();
    fs::create_dir_all(dir.join("questions/algorithm")).unwrap();
    for f in ["schema.json", "sources.yaml", "topics.yaml"] {
        fs::copy(repo().join("content").join(f), dir.join(f)).unwrap();
    }
    fs::write(dir.join("notes/algorithm/n1.md"), NOTE).unwrap();
    for (id, text) in questions {
        fs::write(dir.join(format!("questions/algorithm/{id}.md")), text).unwrap();
    }
    dir
}

fn load_fixture(dir: &Path) -> Result<Store, LoadError> {
    content::load(dir, &repo().join("pipeline/manifests/videos.json"))
}

fn errors(r: Result<Store, LoadError>) -> String {
    match r {
        Err(e @ LoadError::Invalid(_)) => e.to_string(),
        Err(e) => panic!("unexpected error kind: {e}"),
        Ok(_) => panic!("fixture should not load"),
    }
}

#[tokio::test]
async fn follow_ups_are_served_in_order_with_the_card() {
    // Written out of order on purpose.
    let fus = format!(
        "followUps:\n{}{}{}",
        follow_up("c1", 3),
        follow_up("c1", 1),
        follow_up("c1", 2)
    );
    let dir = fixture(
        "followups",
        &[("c1", concept("c1", &fus)), ("c2", concept("c2", ""))],
    );
    let (_, list) = get(load_fixture(&dir).unwrap(), "/api/cards").await;
    let has: Vec<_> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["hasFollowUps"].clone())
        .collect();
    assert_eq!(has, [Value::Bool(true), Value::Bool(false)]);

    let (_, v) = get(load_fixture(&dir).unwrap(), "/api/cards/c1").await;
    let f = v["followUps"].as_array().unwrap();
    assert_eq!(
        f.iter()
            .map(|x| x["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["c1-f1", "c1-f2", "c1-f3"]
    );
    assert_eq!(f[0]["promptMd"], "p1");
    assert!(f[0].get("sampleFeedbackKo").is_none());

    let (_, v) = get(load_fixture(&dir).unwrap(), "/api/cards/c2").await;
    assert!(v.get("followUps").is_none());
}

const HIDDEN: &str = "hidden: { reason: r, decidedBy: human, date: 2026-12-02 }\n";

#[tokio::test]
async fn hidden_cards_are_left_out_of_every_route() {
    let dir = fixture(
        "hidden",
        &[("c1", concept("c1", HIDDEN)), ("c2", concept("c2", ""))],
    );
    let (_, list) = get(load_fixture(&dir).unwrap(), "/api/cards").await;
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["id"], "c2");
    let (status, _) = get(load_fixture(&dir).unwrap(), "/api/cards/c1").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, topics) = get(load_fixture(&dir).unwrap(), "/api/topics").await;
    let algo = topics["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "algorithm")
        .unwrap();
    assert_eq!(algo["cardCounts"]["concept"], 1);
    let (_, queue) = get(load_fixture(&dir).unwrap(), "/api/review/queue").await;
    let ids: Vec<_> = queue["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["questionId"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids, ["c2"]);
}

#[test]
fn hidden_cards_are_still_validated() {
    let bad = concept(
        "c1",
        "hidden: { reason: r, decidedBy: claude-code, date: 2026-12-02 }\n",
    );
    let e = errors(load_fixture(&fixture("hidden-bad", &[("c1", bad)])));
    assert!(
        e.contains("questions/algorithm/c1.md") && e.contains("decidedBy"),
        "{e}"
    );
}

#[test]
fn follow_up_with_foreign_id_is_rejected() {
    let fus = format!(
        "followUps:\n{}{}{}",
        follow_up("c1", 1),
        follow_up("other", 2),
        follow_up("c1", 3)
    );
    let e = errors(load_fixture(&fixture(
        "fu-id",
        &[("c1", concept("c1", &fus))],
    )));
    assert!(e.contains("followUp id other-f2 must be c1-f2"), "{e}");
}

#[test]
fn follow_ups_must_be_exactly_three() {
    let fus = format!("followUps:\n{}{}", follow_up("c1", 1), follow_up("c1", 2));
    let e = errors(load_fixture(&fixture(
        "fu-count",
        &[("c1", concept("c1", &fus))],
    )));
    assert!(e.contains("followUps"), "{e}");
}

#[test]
fn schema_violation_is_reported_with_the_file() {
    let bad = concept("c1", "").replace("difficulty: basic\n", "");
    let e = errors(load_fixture(&fixture("schema", &[("c1", bad)])));
    assert!(
        e.contains("questions/algorithm/c1.md") && e.contains("difficulty"),
        "{e}"
    );
}

#[test]
fn dangling_note_reference_is_rejected() {
    let bad = concept("c1", "").replace("noteId: n1", "noteId: missing-note");
    let e = errors(load_fixture(&fixture("note-ref", &[("c1", bad)])));
    assert!(
        e.contains("reviewTarget.noteId missing-note not found"),
        "{e}"
    );
}

#[test]
fn concept_without_explanation_is_rejected() {
    let bad = concept("c1", "").replace("## 해설\n\nA.\n", "");
    let e = errors(load_fixture(&fixture("no-expl", &[("c1", bad)])));
    assert!(e.contains("needs a '## 해설' section"), "{e}");
}

#[test]
fn file_name_must_equal_id() {
    let e = errors(load_fixture(&fixture(
        "name",
        &[("other-name", concept("c1", ""))],
    )));
    assert!(e.contains("file name must equal id"), "{e}");
}

#[cfg(unix)]
#[test]
fn symlinks_are_rejected() {
    let dir = fixture("symlink", &[("c1", concept("c1", ""))]);
    std::os::unix::fs::symlink(
        dir.join("questions/algorithm/c1.md"),
        dir.join("questions/algorithm/c2.md"),
    )
    .unwrap();
    let e = errors(load_fixture(&dir));
    assert!(e.contains("symlinks are not allowed"), "{e}");
}

// ---------- cross-review regressions ----------

#[tokio::test]
async fn query_errors_do_not_reflect_input() {
    for uri in ["/api/cards?type=%3Cscript%3E", "/api/cards?%3Cscript%3E=1"] {
        let (s, v) = get(real_store(), uri).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        let msg = v["error"]["message"].as_str().unwrap();
        assert!(
            !msg.contains("script") && !msg.contains("deserialize"),
            "{msg}"
        );
        assert!(msg.contains("type=concept|quiz|open|mcq"), "{msg}");
    }
}

#[cfg(unix)]
#[test]
fn symlinked_top_level_file_is_rejected() {
    let dir = fixture("symlink-top", &[("c1", concept("c1", ""))]);
    let real = dir.join("topics.real.yaml");
    fs::rename(dir.join("topics.yaml"), &real).unwrap();
    std::os::unix::fs::symlink(&real, dir.join("topics.yaml")).unwrap();
    match load_fixture(&dir) {
        Err(e @ LoadError::Io { .. }) => {
            assert!(e.to_string().contains("symlinks are not allowed"));
        }
        other => panic!("expected Io error, got {:?}", other.err()),
    }
}

#[cfg(unix)]
#[test]
fn symlinked_content_subdir_is_rejected() {
    let dir = fixture("symlink-dir", &[("c1", concept("c1", ""))]);
    let real = dir.join("questions-real");
    fs::rename(dir.join("questions"), &real).unwrap();
    std::os::unix::fs::symlink(&real, dir.join("questions")).unwrap();
    let e = errors(load_fixture(&dir));
    assert!(e.contains("symlinks are not allowed"), "{e}");
}

#[test]
fn note_from_summary_link_source_is_rejected() {
    let dir = fixture("note-summary-link", &[("c1", concept("c1", ""))]);
    let note = NOTE.replace(
        "sourceId: jbee-interview-beginner",
        "sourceId: cs329z-2026au",
    );
    fs::write(dir.join("notes/algorithm/n1.md"), note).unwrap();
    let e = errors(load_fixture(&dir));
    assert!(
        e.contains("notes/algorithm/n1.md: source cs329z-2026au is summary_link"),
        "{e}"
    );
}

#[test]
fn prompt_heading_must_be_a_whole_line() {
    let bad = concept("c1", "").replace("## 문제\n", "## 문제점\n");
    let e = errors(load_fixture(&fixture("heading", &[("c1", bad)])));
    assert!(e.contains("'## 문제' line"), "{e}");
}

// ---------- exam track (eip, 정보처리기사 필기) ----------

fn eip(id: &str, card_type: &str, target: &str, extra: &str, body: &str) -> String {
    format!(
        "---
id: {id}
topicId: eip-w-db-sql-use
sourceId: eip-original
type: {card_type}
difficulty: basic
roles: [eip]
examStandards: [eip-w-2027]
syllabusRefs: ['2.2.2.4']
reviewTarget: {{ cardId: {target} }}
status: draft
generation: {{ by: claude-code, model: test, at: 2026-12-02 }}
{extra}---

{body}"
    )
}

const QA: &str = "## 문제\n\nQ?\n\n## 해설\n\nA.\n";
const MCQ_EXTRA: &str = "choices: [a, b, c, d]\nanswerIndex: 1\n";

#[tokio::test]
async fn eip_cards_load_and_link_to_their_concept_card() {
    let dir = fixture(
        "eip-ok",
        &[
            ("e1", eip("e1", "concept", "e2", "", QA)),
            ("e2", eip("e2", "concept", "e1", "", QA)),
            ("q1", eip("q1", "mcq", "e1", MCQ_EXTRA, QA)),
        ],
    );
    let (_, v) = get(load_fixture(&dir).unwrap(), "/api/cards/q1").await;
    assert_eq!(v["reviewTarget"]["cardId"], "e1");
    assert_eq!(v["roles"], json!(["eip"]));
    assert_eq!(v["attribution"]["sourceId"], "eip-original");
}

#[test]
fn eip_card_target_must_be_another_concept_card() {
    let e = errors(load_fixture(&fixture(
        "eip-target",
        &[
            ("e1", eip("e1", "concept", "q2", "", QA)),
            ("q1", eip("q1", "mcq", "missing", MCQ_EXTRA, QA)),
            ("q2", eip("q2", "mcq", "e1", MCQ_EXTRA, QA)),
        ],
    )));
    assert!(e.contains("reviewTarget.cardId missing not found"), "{e}");
    assert!(
        e.contains("e1: reviewTarget.cardId q2 must be another concept card"),
        "{e}"
    );
}

#[test]
fn exposed_card_may_not_target_a_hidden_concept_card() {
    let hidden = "hidden: { reason: r, decidedBy: human, date: 2026-12-02 }\n";
    let e = errors(load_fixture(&fixture(
        "eip-target-hidden",
        &[
            ("e1", eip("e1", "concept", "e2", hidden, QA)),
            ("e2", eip("e2", "concept", "e1", hidden, QA)),
            ("q1", eip("q1", "mcq", "e1", MCQ_EXTRA, QA)),
        ],
    )));
    // q1 is exposed and would link to a 404; the hidden pair may point at each other.
    assert!(e.contains("q1: reviewTarget.cardId e1 is hidden"), "{e}");
    assert!(
        !e.contains("e1: reviewTarget") && !e.contains("e2: reviewTarget"),
        "{e}"
    );
}

#[test]
fn mcq_without_explanation_is_rejected() {
    let e = errors(load_fixture(&fixture(
        "eip-no-expl",
        &[
            ("e1", eip("e1", "concept", "e2", "", QA)),
            ("e2", eip("e2", "concept", "e1", "", QA)),
            ("q1", eip("q1", "mcq", "e1", MCQ_EXTRA, "## 문제\n\nQ?\n")),
        ],
    )));
    assert!(e.contains("mcq question needs a '## 해설' section"), "{e}");
}

#[test]
fn eip_card_without_exam_standard_is_rejected() {
    let bad = eip("q1", "mcq", "e1", MCQ_EXTRA, QA).replace("examStandards: [eip-w-2027]\n", "");
    let e = errors(load_fixture(&fixture("eip-std", &[("q1", bad)])));
    assert!(e.contains("examStandards"), "{e}");
}

#[test]
fn eip_rules_from_the_exam_manifest_are_enforced() {
    let e = errors(load_fixture(&fixture(
        "eip-manifest",
        &[
            ("e1", eip("e1", "concept", "e2", "", QA)),
            ("e2", eip("e2", "concept", "e1", "", QA)),
            (
                "q1",
                eip(
                    "q1",
                    "mcq",
                    "e1",
                    "choices: [a, b, c]\nanswerIndex: 1\n",
                    QA,
                ),
            ),
            (
                "q2",
                eip("q2", "mcq", "e1", MCQ_EXTRA, QA).replace("'2.2.2.4'", "'2.2.2.9'"),
            ),
            (
                "q3",
                eip("q3", "mcq", "e1", MCQ_EXTRA, QA).replace("eip-w-db-sql-use", "algorithm"),
            ),
        ],
    )));
    assert!(
        e.contains("q1.md: eip-w-2027 mcq needs exactly 4 choices"),
        "{e}"
    );
    assert!(e.contains("syllabusRef 2.2.2.9 not in eip-w-2027"), "{e}");
    assert!(
        e.contains("role eip and a topic under eip-written go together"),
        "{e}"
    );
}

#[test]
fn eip_concept_needs_no_review_target() {
    let concept = eip("e1", "concept", "x", "", QA).replace("reviewTarget: { cardId: x }\n", "");
    let dir = fixture("eip-concept-no-target", &[("e1", concept)]);
    let store = load_fixture(&dir).unwrap();
    assert!(store.card("e1").is_some());
}

// ---------- private overlay (docs/EXAMS_FINANCE.md §10) ----------

/// The fixture plus a `Self-Owned` source `own` (`kind: original`). The license value and the
/// source kind arrive with the exam contract PRs; until then the fixture's schema copy gets them
/// so the loader rule can be tested on either side of those PRs.
fn fixture_with_own_source(name: &str, questions: &[(&str, String)]) -> PathBuf {
    let dir = fixture(name, questions);
    let mut schema: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("schema.json")).unwrap()).unwrap();
    for (enum_at, value) in [
        ("/$defs/license/enum", content::SELF_OWNED),
        ("/$defs/verbatimLicense/enum", content::SELF_OWNED),
        ("/$defs/source/properties/kind/enum", "original"),
    ] {
        let e = schema.pointer_mut(enum_at).unwrap().as_array_mut().unwrap();
        if !e.iter().any(|v| v == value) {
            e.push(value.into());
        }
    }
    fs::write(dir.join("schema.json"), schema.to_string()).unwrap();
    let mut sources = fs::read_to_string(dir.join("sources.yaml")).unwrap();
    sources.push_str(
        "\n- { id: own, url: https://example.com/own, kind: original, license: Self-Owned, reuse: verbatim, attribution: '자체 제작 · 실제 기출 아님', checkedAt: 2026-12-02 }\n",
    );
    fs::write(dir.join("sources.yaml"), sources).unwrap();
    dir
}

fn private_dir(name: &str, questions: &[(&str, String)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "{name}-private-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("questions/algorithm")).unwrap();
    for (id, text) in questions {
        fs::write(dir.join(format!("questions/algorithm/{id}.md")), text).unwrap();
    }
    dir
}

fn own(id: &str) -> String {
    concept(id, "").replace("sourceId: jbee-interview-beginner", "sourceId: own")
}

fn load_private(dir: &Path, private: &Path) -> Result<Store, LoadError> {
    content::load_with_private(
        dir,
        &repo().join("pipeline/manifests/videos.json"),
        Some(private),
    )
}

#[tokio::test]
async fn private_overlay_cards_are_served_with_public_ones() {
    let dir = fixture_with_own_source("overlay", &[("c1", concept("c1", ""))]);
    let private = private_dir("overlay", &[("p1", own("p1"))]);
    let (_, list) = get(load_private(&dir, &private).unwrap(), "/api/cards").await;
    assert_eq!(list["total"], 2);
    let (status, v) = get(load_private(&dir, &private).unwrap(), "/api/cards/p1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["attribution"]["license"], content::SELF_OWNED);
}

#[tokio::test]
async fn missing_private_dir_loads_public_content_only() {
    let dir = fixture_with_own_source("overlay-none", &[("c1", concept("c1", ""))]);
    let (_, list) = get(
        load_private(&dir, &dir.join("no-such-dir")).unwrap(),
        "/api/cards",
    )
    .await;
    assert_eq!(list["total"], 1);
}

#[test]
fn private_card_must_cite_a_self_owned_source() {
    let dir = fixture_with_own_source("overlay-mit", &[("c1", concept("c1", ""))]);
    let private = private_dir("overlay-mit", &[("p1", concept("p1", ""))]);
    let e = errors(load_private(&dir, &private));
    assert!(
        e.contains(
            "private:questions/algorithm/p1.md: private overlay cards must cite a Self-Owned or Third-Party-Private source"
        ),
        "{e}"
    );
}

#[test]
fn self_owned_source_is_refused_in_public_content() {
    let dir = fixture_with_own_source("overlay-leak", &[("c1", own("c1"))]);
    let e = errors(load_fixture(&dir));
    assert!(
        e.contains("Self-Owned source own must not be used in public content/"),
        "{e}"
    );
}

#[test]
fn private_id_may_not_shadow_a_public_card() {
    let dir = fixture_with_own_source("overlay-dup", &[("c1", concept("c1", ""))]);
    let private = private_dir("overlay-dup", &[("c1", own("c1"))]);
    let e = errors(load_private(&dir, &private));
    assert!(e.contains("duplicate id c1"), "{e}");
}

// ---------- past exams (CONTRACT §3.5): Third-Party-Private, overlay only ----------

const PAST: &str = "pastExam: { round: '2022-1', number: 3, origin: official, refs: [{ name: A, retrievedAt: 2026-12-17, answerIndex: 1 }] }\n";

fn past(id: &str, past_exam: &str) -> String {
    eip(id, "mcq", "e1", &format!("{MCQ_EXTRA}{past_exam}"), QA)
        .replace("sourceId: eip-original", "sourceId: eip-past")
}

fn past_fixture(name: &str, private: &[(&str, String)]) -> Result<Store, LoadError> {
    let dir = fixture(
        name,
        &[(
            "e1",
            eip("e1", "concept", "e1", "", QA).replace("reviewTarget: { cardId: e1 }\n", ""),
        )],
    );
    load_private(&dir, &private_dir(name, private))
}

#[tokio::test]
async fn past_exam_card_loads_from_the_overlay_without_leaking_its_key() {
    let store = past_fixture("past-ok", &[("p1", past("p1", PAST))]).unwrap();
    let (status, v) = get(store, "/api/cards/p1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["attribution"]["license"], content::PAST_EXAM_LICENSE);
    let body = v.to_string();
    assert!(
        !body.contains("answerIndex") && !body.contains("pastExam"),
        "{body}"
    );
}

#[test]
fn past_exam_card_is_refused_in_public_content() {
    let e = errors(load_fixture(&fixture(
        "past-leak",
        &[("p1", past("p1", PAST))],
    )));
    assert!(
        e.contains("Third-Party-Private source eip-past must not be used in public content/"),
        "{e}"
    );
}

#[test]
fn past_exam_needs_provenance_and_a_resolution_when_disputed() {
    let disputed = PAST.replace(
        "answerIndex: 1 }]",
        "answerIndex: 1 }, { name: B, retrievedAt: 2026-12-17, answerIndex: 2 }]",
    );
    let e = errors(past_fixture(
        "past-bad",
        &[("p1", past("p1", "")), ("p2", past("p2", &disputed))],
    ));
    assert!(
        e.contains("p1.md: past-exam source and pastExam go together"),
        "{e}"
    );
    assert!(e.contains("p2.md: pastExam refs answer {1, 2}"), "{e}");
    let resolved = disputed.replace(" }\n", ", resolution: 'cross-review: 2' }\n");
    assert!(past_fixture("past-resolved", &[("p2", past("p2", &resolved))]).is_ok());
    let blank = disputed.replace(" }\n", ", resolution: ' ' }\n");
    assert!(past_fixture("past-blank", &[("p2", past("p2", &blank))]).is_err());
}

/// `pipeline/manifests` copy with extra exam files, for `load_exams` rules (same as `ingest check`).
fn manifests_with(name: &str, extra: &[(&str, String)]) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-manifests-{}-{nanos}", std::process::id()));
    fs::create_dir_all(dir.join("exams")).unwrap();
    let src = repo().join("pipeline/manifests");
    fs::copy(src.join("videos.json"), dir.join("videos.json")).unwrap();
    for e in fs::read_dir(src.join("exams")).unwrap() {
        let p = e.unwrap().path();
        fs::copy(&p, dir.join("exams").join(p.file_name().unwrap())).unwrap();
    }
    for (file, text) in extra {
        fs::write(dir.join("exams").join(file), text).unwrap();
    }
    dir
}

fn eip_manifest_with(standard: &str, root_topic: &str) -> String {
    let mut v: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(repo().join("pipeline/manifests/exams/eip-w-2027.json")).unwrap(),
    )
    .unwrap();
    v["standard"] = standard.into();
    v["examSpec"]["rootTopic"] = root_topic.into();
    v.to_string()
}

#[test]
fn exam_manifest_name_must_match_its_standard() {
    let dir = fixture("exam-name", &[("c1", concept("c1", ""))]);
    let m = manifests_with(
        "exam-name",
        &[("y-2030.json", eip_manifest_with("x-2030", "eip-written"))],
    );
    let e = errors(content::load(&dir, &m.join("videos.json")));
    assert!(e.contains("file name must be <standard>.json"), "{e}");
}

#[test]
fn one_track_has_one_root_topic() {
    let dir = fixture("exam-root", &[("c1", concept("c1", ""))]);
    let m = manifests_with(
        "exam-root",
        &[("x-2030.json", eip_manifest_with("x-2030", "eip-w-swdev"))],
    );
    let e = errors(content::load(&dir, &m.join("videos.json")));
    assert!(
        e.contains("another exam of the same track has rootTopic"),
        "{e}"
    );
}

#[test]
fn public_card_may_not_target_a_private_card() {
    let dir = fixture_with_own_source(
        "overlay-target",
        &[
            ("e1", eip("e1", "concept", "e2", "", QA)),
            ("e2", eip("e2", "concept", "e1", "", QA)),
            ("q1", eip("q1", "mcq", "p1", MCQ_EXTRA, QA)),
        ],
    );
    let private = private_dir("overlay-target", &[("p1", own("p1"))]);
    let e = errors(load_private(&dir, &private));
    assert!(
        e.contains("q1: public card may not target private overlay card p1"),
        "{e}"
    );
}

#[test]
fn volatile_topic_cards_need_basis_and_as_of() {
    let mut v: Value = serde_json::from_str(
        &fs::read_to_string(repo().join("pipeline/manifests/exams/eip-w-2027.json")).unwrap(),
    )
    .unwrap();
    for s in v["subjects"].as_array_mut().unwrap() {
        for i in s["items"].as_array_mut().unwrap() {
            if i["topicId"] == "eip-w-db-sql-use" {
                i["volatile"] = true.into();
            }
        }
    }
    let m = manifests_with("volatile", &[("eip-w-2027.json", v.to_string())]);
    let basis = "basis: [{ kind: other, ref: r }]\nasOf: 2026-12-14\n";
    let dir = fixture(
        "volatile",
        &[
            ("e1", eip("e1", "concept", "e2", basis, QA)),
            ("e2", eip("e2", "concept", "e1", "", QA)),
        ],
    );
    let e = errors(content::load(&dir, &m.join("videos.json")));
    assert!(
        e.contains("e2.md: topic eip-w-db-sql-use is amended over time"),
        "{e}"
    );
    assert!(!e.contains("e1.md: topic"), "{e}");
}
