//! Interview track: loader rules for `scopeRefs` cards (CONTRACT §3.6) and the mock interview
//! API (docs/API.md §6), on fixture content with a temporary `SQLite` file per test.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{DateTime, Duration, FixedOffset, TimeZone, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use study_server::content::{self, LoadError, Store};
use study_server::review::{Db, Review};
use tower::ServiceExt;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn unique(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}-{nanos}", std::process::id()))
}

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

/// A complete interview card (CONTRACT §3.6). `extra` goes into the frontmatter.
fn card(id: &str, topic: &str, scope: &str, card_type: &str, body: &str, extra: &str) -> String {
    let mut fus = String::new();
    for i in 1..=3 {
        writeln!(
            fus,
            "  - {{ id: {id}-f{i}, order: {i}, promptMd: p, hintKo: h, rubricKeywords: [k], modelAnswerKo: a, maxScore: 10 }}"
        )
        .unwrap();
    }
    format!(
        "---
id: {id}
topicId: {topic}
sourceId: interview-original
type: {card_type}
difficulty: intermediate
roles: [mle, rs]
reviewTarget: {{ noteId: n1 }}
status: draft
generation: {{ by: claude-code, model: test, at: 2026-12-31 }}
scopeRefs: [{scope}]
coreAnswerKo: {core}
pitfalls: [캐시 무효화를 잊는다]
references:
  - {{ title: System Design Primer, url: 'https://github.com/donnemartin/system-design-primer' }}
rubric:
  mustHave: [x]
  criteria: [{{ id: c1, desc: d, points: 10 }}]
  modelAnswerKo: 모범답안
followUps:
{fus}{extra}---

{body}",
        core = "가".repeat(120),
    )
}

const BODY: &str = "## 문제\n\nQ?\n\n## 해설\n\n깊은 답.\n";

fn sd(id: &str, scope: &str) -> (String, String) {
    (
        id.to_owned(),
        card(id, "system-design", scope, "concept", BODY, ""),
    )
}

fn fixture(name: &str, questions: &[(String, String)]) -> PathBuf {
    let dir = unique(name);
    fs::create_dir_all(dir.join("notes/algorithm")).unwrap();
    fs::create_dir_all(dir.join("questions/interview")).unwrap();
    for f in ["schema.json", "sources.yaml", "topics.yaml"] {
        fs::copy(repo().join("content").join(f), dir.join(f)).unwrap();
    }
    fs::write(dir.join("notes/algorithm/n1.md"), NOTE).unwrap();
    for (id, text) in questions {
        fs::write(dir.join(format!("questions/interview/{id}.md")), text).unwrap();
    }
    dir
}

fn load(dir: &Path) -> Result<Store, LoadError> {
    content::load(dir, &repo().join("pipeline/manifests/videos.json"))
}

fn errors(r: Result<Store, LoadError>) -> String {
    match r {
        Err(e @ LoadError::Invalid(_)) => e.to_string(),
        Err(e) => panic!("unexpected error kind: {e}"),
        Ok(_) => panic!("fixture should not load"),
    }
}

// ---------- loader ----------

#[test]
fn a_valid_interview_card_loads_with_its_domain() {
    let store = load(&fixture("iv-ok", &[sd("q1", "sd-cache")])).unwrap();
    let iv = store.card("q1").unwrap().interview.as_ref().unwrap();
    assert_eq!(iv.domain, "sd");
    assert_eq!(iv.scope_refs, ["sd-cache"]);
    assert_eq!(store.interview().domains.len(), 6);
}

#[test]
fn loader_checks_scope_refs_like_ingest_check() {
    let bad = [
        (sd("q1", "sd-nope"), "scopeRef sd-nope not in"),
        (
            (
                "q1".into(),
                card("q1", "network", "sd-cache", "concept", BODY, ""),
            ),
            "topic network is not a sd topic",
        ),
        (
            (
                "q1".into(),
                card(
                    "q1",
                    "system-design",
                    "sd-cache",
                    "open",
                    "## 문제\n\nQ?\n",
                    "",
                ),
            ),
            "needs a '## 해설' section",
        ),
        (
            (
                "q1".into(),
                card("q1", "system-design", "sd-cases", "open", BODY, ""),
            ),
            "design case needs ### 요구사항",
        ),
        (
            (
                "q1".into(),
                card("q1", "algorithm", "c-graph", "concept", BODY, ""),
            ),
            "coding-pattern topic c-graph needs a coding block",
        ),
        (
            (
                "q1".into(),
                card(
                    "q1",
                    "system-design",
                    "sd-cache",
                    "concept",
                    BODY,
                    "coding:\n  pattern: p\n  problems:\n    - { title: t, selfMade: true, keyIdea: k, time: 'O(1)', space: 'O(1)' }\n",
                ),
            ),
            "coding block goes with coding-pattern scope topics only",
        ),
        (
            (
                "q1".into(),
                card(
                    "q1",
                    "system-design",
                    "sd-cache, sd-nope",
                    "concept",
                    BODY,
                    "",
                ),
            ),
            "scopeRef sd-nope not in",
        ),
        (
            (
                "q1".into(),
                card(
                    "q1",
                    "system-design",
                    "sd-cases",
                    "open",
                    "## 문제\n\nQ\n\n## 해설\n\n### 추정\n\n### 요구사항\n\n### 설계\n\n### 병목\n\n### 트레이드오프\n",
                    "",
                ),
            ),
            "sections must be in this order",
        ),
    ];
    for ((id, text), want) in bad {
        let e = errors(load(&fixture("iv-bad", &[(id, text)])));
        assert!(e.contains(want), "want {want:?} in {e}");
    }
}

#[test]
fn without_the_scope_manifest_every_interview_card_fails() {
    // A manifest directory with videos.json but no interview/.
    let manifests = unique("iv-no-manifest");
    fs::create_dir_all(&manifests).unwrap();
    fs::copy(
        repo().join("pipeline/manifests/videos.json"),
        manifests.join("videos.json"),
    )
    .unwrap();
    let dir = fixture("iv-no-manifest-content", &[sd("q1", "sd-cache")]);
    let e = errors(content::load(&dir, &manifests.join("videos.json")));
    assert!(e.contains("scopeRef sd-cache not in"), "{e}");
}

#[test]
fn a_design_case_with_all_five_sections_loads() {
    let body = "## 문제\n\n설계하세요.\n\n## 해설\n\n### 요구사항\n\na\n\n### 추정\n\nb\n\n### 설계\n\nc\n\n### 병목\n\nd\n\n### 트레이드오프\n\ne\n";
    let text = card("d1", "system-design", "sd-cases", "open", body, "");
    let store = load(&fixture("iv-design", &[("d1".into(), text)])).unwrap();
    let iv = store.card("d1").unwrap().interview.as_ref().unwrap();
    assert_eq!(iv.template.as_deref(), Some("design"));
}

#[test]
fn a_coding_card_needs_its_pattern_block() {
    let coding = "coding:\n  pattern: 그래프 탐색\n  problems:\n    - { title: 섬 세기, selfMade: true, keyIdea: BFS, time: 'O(V+E)', space: 'O(V)' }\n";
    let text = card("k1", "algorithm", "c-graph", "concept", BODY, coding);
    let store = load(&fixture("iv-coding", &[("k1".into(), text)])).unwrap();
    let iv = store.card("k1").unwrap().interview.as_ref().unwrap();
    assert_eq!(iv.domain, "coding");
    assert_eq!(iv.coding.as_ref().unwrap().problems.len(), 1);
}

// ---------- API ----------

const TOKEN: &str = "test-token-0123456789";

/// 2026-12-31 12:00 KST.
fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 31, 3, 0, 0).unwrap()
}

struct App {
    store: Arc<Store>,
    clock: Arc<AtomicI64>,
    db: PathBuf,
    /// The server has `STUDY_API_TOKEN` set.
    token: bool,
    /// Requests send the token.
    auth: bool,
}

impl App {
    fn new(name: &str, questions: &[(String, String)]) -> Self {
        let db = unique(name).with_extension("db");
        Self {
            store: Arc::new(load(&fixture(name, questions)).unwrap()),
            clock: Arc::new(AtomicI64::new(t0().timestamp_millis())),
            db,
            token: false,
            auth: false,
        }
    }

    fn advance(&self, d: Duration) {
        self.clock.fetch_add(d.num_milliseconds(), Ordering::SeqCst);
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, Value) {
        let clock = self.clock.clone();
        let token = self.token.then(|| {
            study_server::config::Config::from_lookup(|k| {
                (k == "STUDY_API_TOKEN").then(|| TOKEN.to_owned())
            })
            .unwrap()
            .api_token
            .unwrap()
        });
        let review = Review::new(
            Db::open(&self.db).unwrap(),
            20,
            FixedOffset::east_opt(9 * 3600).unwrap(),
            token,
            Arc::new(move || {
                DateTime::from_timestamp_millis(clock.load(Ordering::SeqCst)).unwrap()
            }),
        );
        let res = study_server::api::router(self.store.clone(), Arc::new(review))
            .oneshot(req)
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn get(&self, uri: &str) -> (StatusCode, Value) {
        self.send(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }

    async fn post(&self, uri: &str, body: &Value) -> (StatusCode, Value) {
        let mut b = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
        if self.auth {
            b = b.header(header::AUTHORIZATION, format!("Bearer {TOKEN}"));
        }
        self.send(b.body(Body::from(body.to_string())).unwrap())
            .await
    }

    async fn start(&self, domain: &str, count: usize) -> Value {
        let (s, v) = self
            .post(
                "/api/mock/sessions",
                &json!({ "domain": domain, "count": count }),
            )
            .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        v
    }

    async fn score(&self, session: &Value, card: &str, score: u8) -> (StatusCode, Value) {
        let id = &session["sessionId"];
        self.post(
            &format!("/api/mock/sessions/{id}/answers"),
            &json!({ "cardId": card, "selfScore": score, "elapsedSec": 90 }),
        )
        .await
    }

    async fn finish(&self, session: &Value) -> (StatusCode, Value) {
        let id = &session["sessionId"];
        self.post(&format!("/api/mock/sessions/{id}/finish"), &json!({}))
            .await
    }
}

fn items(session: &Value) -> Vec<String> {
    session["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["questionId"].as_str().unwrap().to_owned())
        .collect()
}

/// `n` sd concept cards spread over 8 scope topics (at most 2 each up to 16 cards, so the
/// per-topic cap never bites).
fn sd_cards(n: usize) -> Vec<(String, String)> {
    const SCOPES: [&str; 8] = [
        "sd-framework",
        "sd-lb",
        "sd-cache",
        "sd-queue",
        "sd-ratelimit",
        "sd-api",
        "sd-storage",
        "sd-observability",
    ];
    (0..n)
        .map(|i| sd(&format!("s{i:02}"), SCOPES[i % 8]))
        .collect()
}

#[tokio::test]
async fn card_view_carries_the_interview_fields_and_the_deep_answer_for_open_cards() {
    let open = card("o1", "system-design", "sd-cache", "open", BODY, "");
    let app = App::new("iv-view", &[("o1".into(), open)]);
    let (s, v) = app.get("/api/cards/o1").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["interview"]["domain"], "sd");
    assert_eq!(v["interview"]["scopeRefs"], json!(["sd-cache"]));
    assert_eq!(v["interview"]["pitfalls"].as_array().unwrap().len(), 1);
    assert!(v["explanationMd"].as_str().unwrap().contains("깊은 답"));
    assert_eq!(v["modelAnswerKo"], "모범답안");
}

#[tokio::test]
async fn a_session_asks_questions_only_and_scores_feed_fsrs_and_readiness() {
    let app = App::new("iv-flow", &sd_cards(3));
    let session = app.start("sd", 3).await;
    assert_eq!(session["poolSize"], 3);
    let ids = items(&session);
    assert_eq!(ids.len(), 3);
    let first = &session["items"][0];
    assert!(first.get("modelAnswerKo").is_none() && first.get("explanationMd").is_none());
    assert_eq!(first["suggestedSec"], 180);

    let (s, v) = app.score(&session, &ids[0], 2).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["reviewState"], "learning");
    // The same number went into the FSRS log.
    let (_, st) = app.get(&format!("/api/review/{}", ids[0])).await;
    assert_eq!(st["logs"][0]["rating"], 2);

    let (s, v) = app.score(&session, &ids[0], 4).await;
    assert_eq!(
        (s, &v["error"]["code"]),
        (StatusCode::CONFLICT, &json!("MOCK_ALREADY_ANSWERED"))
    );

    let (s, v) = app.finish(&session).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        (v["answered"].as_u64(), v["total"].as_u64()),
        (Some(1), Some(3))
    );
    assert_eq!(v["averageScore"], 2.0);

    let (s, v) = app.score(&session, &ids[1], 3).await;
    assert_eq!(
        (s, &v["error"]["code"]),
        (StatusCode::CONFLICT, &json!("MOCK_SESSION_FINISHED"))
    );
    let (s, _) = app.finish(&session).await;
    assert_eq!(s, StatusCode::CONFLICT);

    let (_, r) = app.get("/api/mock/readiness").await;
    let sd = r["domains"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == "sd")
        .unwrap();
    assert_eq!(
        (sd["answeredCards"].as_u64(), sd["poolCards"].as_u64()),
        (Some(1), Some(3))
    );
    assert_eq!(sd["score"], 2.0);
    assert_eq!(sd["ready"], false);
    assert_eq!(r["ready"], false);
}

#[tokio::test]
async fn the_next_session_asks_weak_cards_first() {
    let app = App::new("iv-order", &sd_cards(4));
    let s1 = app.start("sd", 4).await;
    let ids = items(&s1);
    for (id, score) in ids.iter().zip([4, 1, 3, 2]) {
        assert_eq!(app.score(&s1, id, score).await.0, StatusCode::OK);
    }
    app.finish(&s1).await;
    app.advance(Duration::minutes(5));
    let s2 = app.start("sd", 4).await;
    assert_eq!(
        items(&s2),
        [
            ids[1].clone(),
            ids[3].clone(),
            ids[2].clone(),
            ids[0].clone()
        ]
    );
}

#[tokio::test]
async fn ten_strong_cards_and_a_recent_session_make_a_domain_ready() {
    let app = App::new("iv-ready", &sd_cards(10));
    let s = app.start("sd", 10).await;
    for id in items(&s) {
        app.score(&s, &id, 3).await;
    }
    let (_, r) = app.get("/api/mock/readiness").await;
    let sd = |r: &Value| {
        r["domains"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["id"] == "sd")
            .unwrap()
            .clone()
    };
    assert_eq!(sd(&r)["ready"], false, "no finished session yet");
    app.finish(&s).await;
    let (_, r) = app.get("/api/mock/readiness").await;
    assert_eq!(sd(&r)["ready"], true, "{r}");
    assert_eq!(r["ready"], false, "other domains have no cards");
    app.advance(Duration::days(14) + Duration::hours(1));
    let (_, r) = app.get("/api/mock/readiness").await;
    assert_eq!(sd(&r)["ready"], false, "session too old");
}

#[tokio::test]
async fn mock_errors_use_the_api_error_shape() {
    let app = App::new("iv-errors", &sd_cards(1));
    let s = app.start("sd", 1).await;
    let cases = [
        (
            "/api/mock/sessions",
            json!({ "domain": "nope" }),
            StatusCode::BAD_REQUEST,
            "INVALID_BODY",
        ),
        (
            "/api/mock/sessions",
            json!({ "domain": "sd", "count": 0 }),
            StatusCode::BAD_REQUEST,
            "INVALID_BODY",
        ),
        (
            "/api/mock/sessions",
            json!({ "domain": "sd", "x": 1 }),
            StatusCode::BAD_REQUEST,
            "INVALID_BODY",
        ),
        (
            "/api/mock/sessions",
            json!({ "domain": "sd", "timeLimitSec": 5 }),
            StatusCode::BAD_REQUEST,
            "INVALID_BODY",
        ),
        (
            "/api/mock/sessions",
            json!({ "domain": "ml" }),
            StatusCode::CONFLICT,
            "MOCK_POOL_EMPTY",
        ),
        (
            "/api/mock/sessions/999/answers",
            json!({ "cardId": "s00", "selfScore": 3, "elapsedSec": 1 }),
            StatusCode::NOT_FOUND,
            "MOCK_SESSION_NOT_FOUND",
        ),
        (
            "/api/mock/sessions/abc/finish",
            json!({}),
            StatusCode::NOT_FOUND,
            "MOCK_SESSION_NOT_FOUND",
        ),
        (
            "/api/mock/sessions/999/finish",
            json!({}),
            StatusCode::NOT_FOUND,
            "MOCK_SESSION_NOT_FOUND",
        ),
    ];
    for (uri, body, status, code) in cases {
        let (st, v) = app.post(uri, &body).await;
        assert_eq!(
            (st, &v["error"]["code"]),
            (status, &json!(code)),
            "{uri} {body}"
        );
        assert!(v["error"]["message"].is_string());
    }
    let id = &s["sessionId"];
    let answers = format!("/api/mock/sessions/{id}/answers");
    for (body, code) in [
        (
            json!({ "cardId": "s00", "selfScore": 5, "elapsedSec": 1 }),
            "INVALID_BODY",
        ),
        (
            json!({ "cardId": "s00", "selfScore": 3, "elapsedSec": -1 }),
            "INVALID_BODY",
        ),
        (
            json!({ "cardId": "Bad Id", "selfScore": 3, "elapsedSec": 1 }),
            "INVALID_ID",
        ),
        // Never in the session: refused as such, before the store lookup.
        (
            json!({ "cardId": "zz", "selfScore": 3, "elapsedSec": 1 }),
            "INVALID_BODY",
        ),
    ] {
        let (_, v) = app.post(&answers, &body).await;
        assert_eq!(v["error"]["code"], code, "{body}");
    }
    let (st, v) = app.finish(&s).await;
    assert_eq!(
        (st, &v["error"]["code"]),
        (StatusCode::CONFLICT, &json!("MOCK_NOTHING_ANSWERED"))
    );
}

#[tokio::test]
async fn mock_writes_need_the_token_when_one_is_set() {
    let mut app = App::new("iv-auth", &sd_cards(1));
    app.token = true;
    app.auth = true;
    let s = app.start("sd", 1).await;
    app.auth = false;
    let (st, v) = app
        .post("/api/mock/sessions", &json!({ "domain": "sd" }))
        .await;
    assert_eq!(
        (st, &v["error"]["code"]),
        (StatusCode::UNAUTHORIZED, &json!("UNAUTHORIZED"))
    );
    let (st, _) = app.score(&s, "s00", 3).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    // Reads stay open, like review stats.
    let (st, _) = app.get("/api/mock/readiness").await;
    assert_eq!(st, StatusCode::OK);
}
