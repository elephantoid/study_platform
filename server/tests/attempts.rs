//! `POST /api/attempts` (mcq, deterministic) and the rule that an mcq's answer and
//! explanation never leave the server before an answer is submitted (CONTRACT §3.2).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use study_server::content::{self, Store};
use tower::ServiceExt;

const SECRET: &str = "보기별-해설-비밀문장";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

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

/// Real schema/sources/topics plus one interview concept card, two eip concept cards and
/// one eip mcq whose correct answer is index 2.
fn store() -> Store {
    // Tests run in parallel and the clock can repeat a value: the counter keeps dirs apart.
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("attempts-{}-{nanos}-{n}", std::process::id()));
    fs::create_dir_all(dir.join("questions/x")).unwrap();
    fs::create_dir_all(dir.join("notes")).unwrap();
    for f in ["schema.json", "sources.yaml", "topics.yaml"] {
        fs::copy(repo().join("content").join(f), dir.join(f)).unwrap();
    }
    let qa = "## 문제\n\nQ?\n\n## 해설\n\nA.\n";
    let mcq_body = format!("## 문제\n\n조인은?\n\n## 해설\n\n{SECRET}\n");
    let files = [
        ("e1", eip("e1", "concept", "e2", "", qa)),
        ("e2", eip("e2", "concept", "e1", "", qa)),
        (
            "q1",
            eip(
                "q1",
                "mcq",
                "e1",
                "choices: [가, 나, 다, 라]\nanswerIndex: 2\n",
                &mcq_body,
            ),
        ),
    ];
    for (id, text) in files {
        fs::write(dir.join(format!("questions/x/{id}.md")), text).unwrap();
    }
    content::load(&dir, &repo().join("pipeline/manifests/videos.json")).unwrap()
}

fn real_store() -> Store {
    let r = repo();
    content::load(
        &r.join("content"),
        &r.join("pipeline/manifests/videos.json"),
    )
    .unwrap()
}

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

async fn send(store: Store, req: Request<Body>) -> (StatusCode, String) {
    let res = router(store).oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn get(store: Store, uri: &str) -> (StatusCode, String) {
    send(store, Request::get(uri).body(Body::empty()).unwrap()).await
}

async fn attempt(store: Store, body: &str) -> (StatusCode, Value) {
    let req = Request::post("/api/attempts")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let (s, text) = send(store, req).await;
    (s, serde_json::from_str(&text).unwrap())
}

#[tokio::test]
async fn mcq_answer_and_explanation_are_not_sent_before_an_attempt() {
    for uri in [
        "/api/cards/q1",
        "/api/cards",
        "/api/cards?type=mcq",
        "/api/cards?role=eip&standard=eip-w-2027",
        "/api/review/queue?limit=200",
        "/api/review/q1",
    ] {
        let (s, text) = get(store(), uri).await;
        assert_eq!(s, StatusCode::OK, "{uri}: {text}");
        assert!(
            !text.contains("answerIndex"),
            "{uri} leaks answerIndex: {text}"
        );
        assert!(!text.contains("correctIndex"), "{uri}: {text}");
        assert!(
            !text.contains(SECRET),
            "{uri} leaks the explanation: {text}"
        );
        assert!(!text.contains("explanationMd\":\"보기"), "{uri}: {text}");
    }
    // The card itself still carries the choices.
    let (_, text) = get(store(), "/api/cards/q1").await;
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["choices"], json!(["가", "나", "다", "라"]));
    assert!(v.get("explanationMd").is_none());
}

#[tokio::test]
async fn correct_answer_passes_with_explanation() {
    let (s, v) = attempt(store(), r#"{"questionId":"q1","answer":2}"#).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["correct"], true);
    assert_eq!(v["verdict"], "pass");
    assert_eq!(v["score"], 1);
    assert_eq!(v["maxScore"], 1);
    assert_eq!(v["chosenIndex"], 2);
    assert_eq!(v["correctIndex"], 2);
    assert_eq!(v["suggestedRating"], 3);
    assert_eq!(v["explanationMd"], SECRET);
    assert_eq!(v["criteria"], json!([]));
}

#[tokio::test]
async fn wrong_answer_fails_and_suggests_again() {
    let (s, v) = attempt(store(), r#"{"questionId":"q1","answer":0}"#).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["correct"], false);
    assert_eq!(v["verdict"], "fail");
    assert_eq!(v["score"], 0);
    assert_eq!(v["correctIndex"], 2);
    assert_eq!(v["suggestedRating"], 1);
    assert_eq!(v["feedbackKo"], "오답입니다. 정답은 3번입니다.");
}

#[tokio::test]
async fn bad_attempts_are_rejected_without_revealing_the_answer() {
    for (body, code) in [
        (r#"{"questionId":"q1","answer":4}"#, "INVALID_BODY"),
        (r#"{"questionId":"q1","answer":-1}"#, "INVALID_BODY"),
        (r#"{"questionId":"q1","answer":"2"}"#, "INVALID_BODY"),
        (r#"{"questionId":"q1","answer":1.5}"#, "INVALID_BODY"),
        (r#"{"questionId":"q1"}"#, "INVALID_BODY"),
        (r#"{"questionId":"q1","answer":2,"x":1}"#, "INVALID_BODY"),
        (r#"{"questionId":"e1","answer":0}"#, "INVALID_BODY"),
        (r#"{"questionId":"nope","answer":0}"#, "CARD_NOT_FOUND"),
        (r#"{"questionId":"../x","answer":0}"#, "INVALID_ID"),
    ] {
        let (s, v) = attempt(store(), body).await;
        assert_eq!(v["error"]["code"], code, "{body}: {v}");
        assert!(s.is_client_error(), "{body}");
        let text = v.to_string();
        assert!(
            !text.contains(SECRET) && !text.contains("correctIndex"),
            "{body}: {text}"
        );
    }
}

#[tokio::test]
async fn attempt_needs_a_json_body() {
    let req = Request::post("/api/attempts")
        .body(Body::from(r#"{"questionId":"q1","answer":2}"#))
        .unwrap();
    let (s, text) = send(store(), req).await;
    assert_eq!(s, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{text}");
}

#[tokio::test]
async fn open_cards_wait_for_the_model_grader() {
    let store = real_store();
    let open = store
        .cards()
        .iter()
        .find(|c| c.card_type == study_server::content::model::CardType::Open)
        .unwrap()
        .id
        .clone();
    let (s, v) = attempt(
        store,
        &json!({ "questionId": open, "answer": "답" }).to_string(),
    )
    .await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert_eq!(v["error"]["code"], "GRADER_UNAVAILABLE");
}

#[tokio::test]
async fn standard_filter_keeps_only_tagged_cards_and_accepts_a_list() {
    // AG review of #22: a standard filter returns exam cards only; interview cards need no filter.
    let all = real_store().cards().len();
    let (_, text) = get(real_store(), "/api/cards?limit=1").await;
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["total"], all);

    let (_, text) = get(store(), "/api/cards?standard=eip-w-2027").await;
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["total"], 3, "{text}");
    let (_, text) = get(store(), "/api/cards?standard=eip-w-2027,eip-w-2027").await;
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["total"], 3, "a list is accepted: {text}");
    let tagged = real_store()
        .cards()
        .iter()
        .filter(|c| c.exam_standards.iter().any(|s| s == "eip-w-2027"))
        .count();
    let (_, text) = get(real_store(), "/api/cards?standard=eip-w-2027&limit=200").await;
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["total"], tagged, "only tagged cards pass: {text}");
    assert!(
        v["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["roles"] == json!(["eip"])),
        "no interview card passes a standard filter: {text}"
    );

    for uri in [
        "/api/cards?standard=eip-w-2026",
        "/api/cards?standard=eip-w-2027,nope",
        "/api/review/queue?standard=nope",
        "/api/review/queue?role=nope",
    ] {
        let (s, text) = get(store(), uri).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{uri}: {text}");
        assert!(text.contains("INVALID_QUERY"), "{text}");
    }
}

#[tokio::test]
async fn review_queue_filters_by_role() {
    let (s, text) = get(store(), "/api/review/queue?role=eip&limit=200").await;
    assert_eq!(s, StatusCode::OK, "{text}");
    let v: Value = serde_json::from_str(&text).unwrap();
    let ids: Vec<&str> = v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["questionId"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["e1", "e2", "q1"]);
    let (_, text) = get(store(), "/api/review/queue?role=mle&limit=200").await;
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["items"].as_array().unwrap().len(), 0, "{text}");
}

#[test]
fn known_exam_standards_come_from_the_manifests() {
    let mut on_disk: Vec<String> = fs::read_dir(repo().join("pipeline/manifests/exams"))
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|e| {
            let v: Value = serde_json::from_str(&fs::read_to_string(e.path()).ok()?).ok()?;
            (v.get("examSpec").is_some() || v.get("trackSpec").is_some()).then_some(())?;
            Some(v["standard"].as_str()?.to_owned())
        })
        .collect();
    on_disk.sort();
    let store = real_store();
    assert_eq!(store.exam_standards(), on_disk);
    assert_eq!(store.exam_spec("eip-w-2027").unwrap().choice_count, 4);
    // trackSpec-only exams (cim·cca) are known standards without a mock-exam spec.
    assert!(store.exam_standards().contains(&"cim-2026"));
    assert!(store.exam_spec("cim-2026").is_none());
}

#[tokio::test]
async fn attempts_use_the_api_token_when_one_is_set() {
    let token = study_server::config::Config::from_lookup(|k| {
        (k == "STUDY_API_TOKEN").then(|| "t0ken-for-tests-0123456789".to_owned())
    })
    .unwrap()
    .api_token;
    assert!(token.is_some());
    let review = study_server::review::Review::new(
        study_server::review::Db::open_in_memory().unwrap(),
        20,
        chrono::FixedOffset::east_opt(9 * 3600).unwrap(),
        token,
        Arc::new(chrono::Utc::now),
    );
    let app = study_server::api::router(Arc::new(store()), Arc::new(review));
    let body = r#"{"questionId":"q1","answer":2}"#;
    let req = |auth: Option<&str>| {
        let mut b = Request::post("/api/attempts").header(header::CONTENT_TYPE, "application/json");
        if let Some(a) = auth {
            b = b.header(header::AUTHORIZATION, a);
        }
        b.body(Body::from(body)).unwrap()
    };
    let res = app.clone().oneshot(req(None)).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    assert!(!String::from_utf8_lossy(&bytes).contains(SECRET));
    let res = app
        .oneshot(req(Some("Bearer t0ken-for-tests-0123456789")))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
