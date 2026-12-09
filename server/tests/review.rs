//! Review API integration tests: real `content/`, a temporary `SQLite` file per test, and a
//! controllable clock (docs/API.md §4).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{DateTime, Duration, FixedOffset, TimeZone, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use study_server::content::model::RoleId;
use study_server::content::{self, Store};
use study_server::review::{Db, Rating, Review, Scheduler};
use tower::ServiceExt;

const TOKEN: &str = "test-token-0123456789";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn store() -> Arc<Store> {
    let r = repo();
    Arc::new(
        content::load(
            &r.join("content"),
            &r.join("pipeline/manifests/videos.json"),
        )
        .unwrap(),
    )
}

/// A fresh DB file under `target/tmp` (kept for inspection; cargo owns the directory).
fn db_path(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("review-tests");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!("{name}-{}.db", std::process::id()));
    for suffix in ["", "-wal", "-shm"] {
        let f = PathBuf::from(format!("{}{suffix}", p.display()));
        if f.exists() {
            std::fs::remove_file(f).unwrap();
        }
    }
    p
}

/// 2026-12-01 12:00 KST.
fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 3, 0, 0).unwrap()
}

struct App {
    store: Arc<Store>,
    clock: Arc<AtomicI64>,
    path: PathBuf,
    token: Option<&'static str>,
}

impl App {
    fn new(name: &str) -> Self {
        Self {
            store: store(),
            clock: Arc::new(AtomicI64::new(t0().timestamp_millis())),
            path: db_path(name),
            token: None,
        }
    }

    fn with_token(mut self) -> Self {
        self.token = Some(TOKEN);
        self
    }

    fn now(&self) -> DateTime<Utc> {
        DateTime::from_timestamp_millis(self.clock.load(Ordering::SeqCst)).unwrap()
    }

    fn set_now(&self, t: DateTime<Utc>) {
        self.clock.store(t.timestamp_millis(), Ordering::SeqCst);
    }

    fn advance(&self, d: Duration) {
        self.set_now(self.now() + d);
    }

    /// A new router over the same DB file: also what a server restart looks like.
    fn router(&self) -> Router {
        let clock = self.clock.clone();
        let token = self.token.map(|t| {
            study_server::config::Config::from_lookup(|k| {
                (k == "STUDY_API_TOKEN").then(|| t.to_owned())
            })
            .unwrap()
            .api_token
            .unwrap()
        });
        let review = Review::new(
            Db::open(&self.path).unwrap(),
            20,
            FixedOffset::east_opt(9 * 3600).unwrap(),
            token,
            Arc::new(move || {
                DateTime::from_timestamp_millis(clock.load(Ordering::SeqCst)).unwrap()
            }),
        );
        study_server::api::router(self.store.clone(), Arc::new(review))
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, Value, axum::http::HeaderMap) {
        let res = self.router().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, v, headers)
    }

    async fn get(&self, uri: &str) -> (StatusCode, Value) {
        let (s, v, _) = self
            .send(Request::get(uri).body(Body::empty()).unwrap())
            .await;
        (s, v)
    }

    async fn post_raw(
        &self,
        id: &str,
        content_type: Option<&str>,
        auth: Option<&str>,
        body: String,
    ) -> (StatusCode, Value, axum::http::HeaderMap) {
        let mut b = Request::post(format!("/api/review/{id}"));
        if let Some(ct) = content_type {
            b = b.header(header::CONTENT_TYPE, ct);
        }
        if let Some(a) = auth {
            b = b.header(header::AUTHORIZATION, a);
        }
        self.send(b.body(Body::from(body)).unwrap()).await
    }

    async fn rate(&self, id: &str, rating: u8) -> Value {
        let auth = self.token.map(|t| format!("Bearer {t}"));
        let (s, v, _) = self
            .post_raw(
                id,
                Some("application/json"),
                auth.as_deref(),
                json!({ "rating": rating }).to_string(),
            )
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v
    }
}

fn ids(v: &Value) -> Vec<String> {
    v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["questionId"].as_str().unwrap().to_owned())
        .collect()
}

fn iso(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

#[tokio::test]
async fn fresh_queue_offers_new_cards_in_id_order_up_to_the_daily_limit() {
    let app = App::new("fresh");
    let (s, v) = app.get("/api/review/queue").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["dueCount"], 0);
    assert_eq!(v["newCount"], 20);
    assert_eq!(v["newLimit"], 20);
    assert_eq!(v["day"], "2026-12-01");
    let got = ids(&v);
    let mut expected: Vec<String> = app.store.cards().iter().map(|c| c.id.clone()).collect();
    expected.truncate(20);
    assert_eq!(got, expected);
    let first = &v["items"][0];
    assert_eq!(first["state"], "new");
    assert!(first["due"].is_null());
    assert!(first["type"].is_string() && first["topicId"].is_string());
    assert!(first["status"].is_string());

    let (_, v) = app.get("/api/review/queue?limit=3&newLimit=50").await;
    assert_eq!(ids(&v).len(), 3);
    assert_eq!(v["newCount"], 50);
}

#[tokio::test]
async fn role_queue_offers_new_cards_by_that_roles_topic_weight() {
    let app = App::new("role-weight");
    let weight = |topic: &str| -> u8 {
        let t = app.store.topics().iter().find(|t| t.id == topic).unwrap();
        t.roles.get(&RoleId::Mle).copied().unwrap_or(0)
    };
    let (s, v) = app
        .get("/api/review/queue?role=mle&limit=200&newLimit=1000")
        .await;
    assert_eq!(s, StatusCode::OK);
    let items = v["items"].as_array().unwrap();
    assert!(items.len() > 20, "{}", items.len());
    let ws: Vec<u8> = items
        .iter()
        .map(|i| weight(i["topicId"].as_str().unwrap()))
        .collect();
    assert_eq!(ws[0], 3, "an mle queue starts with a core topic");
    assert!(ws.windows(2).all(|w| w[0] >= w[1]), "{ws:?}");
    // Within one weight the id order holds.
    for pair in items.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if weight(a["topicId"].as_str().unwrap()) == weight(b["topicId"].as_str().unwrap()) {
            assert!(a["questionId"].as_str() < b["questionId"].as_str());
        }
    }
}

#[tokio::test]
async fn rating_persists_and_moves_the_card_through_learning() {
    let app = App::new("persist");
    let (_, q) = app.get("/api/review/queue").await;
    let id = ids(&q)[0].clone();

    let r = app.rate(&id, 3).await;
    assert_eq!(r["questionId"], id.as_str());
    assert_eq!(r["state"], "learning");
    assert_eq!(r["scheduledDays"], 0);
    assert_eq!(r["nextDue"], iso(t0() + Duration::minutes(10)));
    assert_eq!(r["reps"], 1);

    // Learning step not due yet: out of the queue, counted as later today.
    let (_, q) = app.get("/api/review/queue").await;
    assert!(!ids(&q).contains(&id));
    assert_eq!(q["laterToday"], 1);
    assert_eq!(q["newCount"], 19);

    // A new router over the same file = a restart. State is still there.
    let (s, st) = app.get(&format!("/api/review/{id}")).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(st["state"], "learning");
    assert_eq!(st["due"], iso(t0() + Duration::minutes(10)));
    assert_eq!(st["logs"].as_array().unwrap().len(), 1);
    assert_eq!(st["logs"][0]["rating"], 3);
    assert_eq!(st["logs"][0]["stateBefore"], "new");

    // Ten minutes later it is due and comes before the new cards.
    app.advance(Duration::minutes(10));
    let (_, q) = app.get("/api/review/queue").await;
    assert_eq!(ids(&q)[0], id);
    assert_eq!(q["items"][0]["state"], "learning");
    assert_eq!(q["dueCount"], 1);

    // Good again graduates it to review with the FSRS interval (4 days, reference sequence).
    let r = app.rate(&id, 3).await;
    assert_eq!(r["state"], "review");
    assert_eq!(r["scheduledDays"], 4);
    let (_, q) = app.get("/api/review/queue").await;
    assert!(!ids(&q).contains(&id));
}

#[tokio::test]
async fn reference_sequence_over_http() {
    // Rated Good each time it falls due: the rs-fsrs/ts-fsrs reference intervals.
    let app = App::new("sequence");
    let id = app.store.cards()[0].id.clone();
    let mut intervals = vec![];
    for _ in 0..6 {
        let r = app.rate(&id, 3).await;
        intervals.push(r["scheduledDays"].as_i64().unwrap());
        let due = DateTime::parse_from_rfc3339(r["nextDue"].as_str().unwrap()).unwrap();
        app.set_now(due.with_timezone(&Utc));
    }
    assert_eq!(intervals, [0, 4, 15, 48, 136, 351]);
}

/// PLAN M3: rating 10 cards updates each card's due by the FSRS rules.
#[tokio::test]
async fn ten_ratings_update_due_by_fsrs() {
    let app = App::new("ten");
    let scheduler = Scheduler::new();
    let ratings = [1u8, 2, 3, 4, 3, 1, 4, 2, 3, 4];
    let cards: Vec<String> = app
        .store
        .cards()
        .iter()
        .take(10)
        .map(|c| c.id.clone())
        .collect();
    // Half of them have history: rated Easy 20 days earlier.
    for id in cards.iter().skip(1).step_by(2) {
        app.set_now(t0() - Duration::days(20));
        app.rate(id, 4).await;
    }
    app.set_now(t0());
    for (id, r) in cards.iter().zip(ratings) {
        let before = if cards.iter().position(|c| c == id).unwrap() % 2 == 1 {
            Some(scheduler.review(None, Rating::Easy, t0() - Duration::days(20)))
        } else {
            None
        };
        let expected = scheduler.review(
            before.as_ref(),
            Rating::from_number(r.into()).unwrap(),
            t0(),
        );
        let got = app.rate(id, r).await;
        assert_eq!(got["nextDue"], iso(expected.due), "{id} rating {r}");
        assert_eq!(got["scheduledDays"], expected.scheduled_days, "{id}");
        let (_, st) = app.get(&format!("/api/review/{id}")).await;
        assert_eq!(st["due"], iso(expected.due), "{id}");
        assert!(
            (st["stability"].as_f64().unwrap() - expected.stability).abs() < 1e-9,
            "{id}"
        );
        assert!(DateTime::parse_from_rfc3339(st["due"].as_str().unwrap()).unwrap() > t0());
    }
    let (_, stats) = app.get("/api/review/stats").await;
    assert_eq!(stats["reviewedToday"], 10);
    assert_eq!(stats["againToday"], 2);
    assert_eq!(stats["tracked"], 10);
    assert_eq!(stats["totalReviews"], 15);
}

#[tokio::test]
async fn new_card_limit_is_per_day() {
    let app = App::new("limit");
    let (_, q) = app.get("/api/review/queue?newLimit=2").await;
    let first = ids(&q);
    assert_eq!(first.len(), 2);
    for id in &first {
        app.rate(id, 4).await; // Easy: straight to review, out of today's queue
    }
    let (_, q) = app.get("/api/review/queue?newLimit=2").await;
    assert_eq!(q["newCount"], 0);
    assert!(ids(&q).is_empty());
    let (_, st) = app.get("/api/review/stats").await;
    assert_eq!(st["newToday"], 2);

    // Midnight KST (15:00 UTC) starts a new day.
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 1, 15, 0, 0).unwrap());
    let (_, q) = app.get("/api/review/queue?newLimit=2").await;
    assert_eq!(q["day"], "2026-12-02");
    assert_eq!(q["newCount"], 2);
    assert!(ids(&q).iter().all(|id| !first.contains(id)));
}

#[tokio::test]
async fn type_and_topic_filters_keep_concept_and_quiz_apart() {
    let app = App::new("filters");
    for (q, quiz) in [("type=concept", false), ("type=quiz", true)] {
        let (s, v) = app
            .get(&format!("/api/review/queue?{q}&limit=200&newLimit=1000"))
            .await;
        assert_eq!(s, StatusCode::OK);
        let want = app
            .store
            .cards()
            .iter()
            .filter(|c| c.card_type.is_quiz() == quiz)
            .count();
        assert_eq!(v["newCount"], want, "{q}");
        for item in v["items"].as_array().unwrap() {
            assert_eq!(item["type"] != "concept", quiz, "{q}");
        }
    }
    let (_, v) = app.get("/api/review/queue?topic=algorithm&limit=200").await;
    assert!(
        v["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["topicId"] == "algorithm")
    );

    // byType in stats
    let quiz_id = app
        .store
        .cards()
        .iter()
        .find(|c| c.card_type.is_quiz())
        .unwrap()
        .id
        .clone();
    let concept_id = app
        .store
        .cards()
        .iter()
        .find(|c| !c.card_type.is_quiz())
        .unwrap()
        .id
        .clone();
    app.rate(&quiz_id, 1).await;
    app.rate(&concept_id, 3).await;
    app.rate(&concept_id, 1).await;
    let (_, st) = app.get("/api/review/stats").await;
    assert_eq!(st["byType"]["quiz"]["reviewedToday"], 1);
    assert_eq!(st["byType"]["concept"]["reviewedToday"], 2);
    assert_eq!(st["againToday"], 2);
    assert_eq!(st["laterToday"], 2);
}

#[tokio::test]
async fn unreviewed_card_state_is_new() {
    let app = App::new("unreviewed");
    let id = app.store.cards()[0].id.clone();
    let (s, v) = app.get(&format!("/api/review/{id}")).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["state"], "new");
    assert!(v["due"].is_null() && v["stability"].is_null() && v["lastReview"].is_null());
    assert_eq!(v["reps"], 0);
    assert_eq!(v["logs"], json!([]));
}

#[tokio::test]
async fn bad_requests_are_rejected_without_writing() {
    let app = App::new("bad");
    let id = app.store.cards()[0].id.clone();
    let json_ct = Some("application/json");
    for (body, code) in [
        (r#"{"rating":0}"#, "INVALID_BODY"),
        (r#"{"rating":5}"#, "INVALID_BODY"),
        (r#"{"rating":"3"}"#, "INVALID_BODY"),
        (r#"{"rating":2.5}"#, "INVALID_BODY"),
        (r#"{"rating":3,"reviewedAt":"2020-01-01"}"#, "INVALID_BODY"),
        (r"{}", "INVALID_BODY"),
        (r"not json", "INVALID_BODY"),
    ] {
        let (s, v, _) = app.post_raw(&id, json_ct, None, body.into()).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(v["error"]["code"], code, "{body}");
        assert!(
            !v["error"]["message"]
                .as_str()
                .unwrap()
                .contains("reviewedAt")
        );
    }
    let (s, v, _) = app
        .post_raw(&id, Some("text/plain"), None, r#"{"rating":3}"#.into())
        .await;
    assert_eq!(s, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(v["error"]["code"], "UNSUPPORTED_MEDIA_TYPE");
    let big = format!(r#"{{"rating":3,"pad":"{}"}}"#, "x".repeat(2048));
    let (s, v, _) = app.post_raw(&id, json_ct, None, big).await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(v["error"]["code"], "PAYLOAD_TOO_LARGE");
    let (s, v, _) = app
        .post_raw("no-such-card", json_ct, None, r#"{"rating":3}"#.into())
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["error"]["code"], "CARD_NOT_FOUND");
    for bad in ["x';DROP%20TABLE%20review_card;--", "Upper", "..%2Fetc"] {
        let (s, v, _) = app
            .post_raw(bad, json_ct, None, r#"{"rating":3}"#.into())
            .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(v["error"]["code"], "INVALID_ID");
    }
    for uri in [
        "/api/review/queue?limit=0",
        "/api/review/queue?limit=201",
        "/api/review/queue?newLimit=1001",
        "/api/review/queue?type=essay",
        "/api/review/queue?topic=x'%20OR%201=1",
        "/api/review/queue?unknown=1",
    ] {
        let (s, v) = app.get(uri).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(v["error"]["code"], "INVALID_QUERY", "{uri}");
    }
    let (s, v, _) = app
        .send(
            Request::put("/api/review/queue")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(s, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(v["error"]["code"], "METHOD_NOT_ALLOWED");

    let (_, st) = app.get("/api/review/stats").await;
    assert_eq!(st["totalReviews"], 0, "nothing was written");
}

#[tokio::test]
async fn token_guards_writes_only() {
    let app = App::new("token").with_token();
    let id = app.store.cards()[0].id.clone();
    let body = || r#"{"rating":3}"#.to_owned();
    let ct = Some("application/json");
    for auth in [
        None,
        Some("Bearer wrong-token-0123456789"),
        Some(TOKEN),
        Some("Basic dGVzdA=="),
    ] {
        let (s, v, h) = app.post_raw(&id, ct, auth, body()).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "{auth:?}");
        assert_eq!(v["error"]["code"], "UNAUTHORIZED");
        assert_eq!(h[header::WWW_AUTHENTICATE], "Bearer");
        assert!(!v.to_string().contains(TOKEN));
    }
    // 401 comes before body/card validation: no probing without the token.
    let (s, _, _) = app
        .post_raw("no-such-card", ct, None, "garbage".into())
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    // Reads stay open.
    let (s, _) = app.get("/api/review/queue").await;
    assert_eq!(s, StatusCode::OK);
    let v = app.rate(&id, 3).await;
    assert_eq!(v["state"], "learning");
}

#[test]
fn migrations_are_idempotent_and_refuse_newer_schemas() {
    let p = db_path("migrate");
    assert_eq!(Db::open(&p).unwrap().schema_version().unwrap(), 1);
    assert_eq!(Db::open(&p).unwrap().schema_version().unwrap(), 1);
    {
        let c = rusqlite_conn(&p);
        c.pragma_update(None, "user_version", 99).unwrap();
    }
    let e = Db::open(&p).unwrap_err().to_string();
    assert!(e.contains("newer"), "{e}");
}

fn rusqlite_conn(p: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open(p).unwrap()
}

/// Real content with one more card hidden (CONTRACT §3 `hidden`), in a fresh directory.
fn store_hiding(id: &str) -> Arc<Store> {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let p = e.unwrap().path();
            let dst = to.join(p.file_name().unwrap());
            if p.is_dir() {
                copy(&p, &dst);
            } else {
                std::fs::copy(&p, &dst).unwrap();
            }
        }
    }
    let r = repo();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("hidden-content-{}-{id}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    copy(&r.join("content"), &dir);
    let file = dir.join(format!("questions/algorithm/{id}.md"));
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("\nhidden:"), "{id} is already hidden");
    let text = text.replacen(
        "\nstatus: ",
        "\nhidden: { reason: test, decidedBy: human, date: 2026-12-02 }\nstatus: ",
        1,
    );
    std::fs::write(&file, text).unwrap();
    Arc::new(content::load(&dir, &r.join("pipeline/manifests/videos.json")).unwrap())
}

#[tokio::test]
async fn a_card_hidden_after_it_was_reviewed_drops_out_of_queue_stats_and_card_routes() {
    // Reviewed while visible, then hidden: the stored state and log stay in the DB but no
    // route may show the card again (the DB is never edited by hiding).
    let mut app = App::new("hidden-after-review");
    let id = "boost-algo-004";
    app.rate(id, 3).await;
    let (_, before) = app.get("/api/review/stats").await;
    assert_eq!(before["tracked"], 1);
    app.advance(Duration::days(2)); // due now
    let (_, q) = app.get("/api/review/queue?limit=200&newLimit=0").await;
    assert!(ids(&q).contains(&id.to_owned()), "{q}");

    app.store = store_hiding(id);
    let (_, q) = app.get("/api/review/queue?limit=200&newLimit=200").await;
    assert!(!ids(&q).contains(&id.to_owned()), "{q}");
    let (_, stats) = app.get("/api/review/stats").await;
    assert_eq!(stats["tracked"], 0, "{stats}");
    assert_eq!(stats["dueNow"], 0, "{stats}");
    let (s, _) = app.get(&format!("/api/review/{id}")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _, _) = app
        .post_raw(
            id,
            Some("application/json"),
            None,
            json!({ "rating": 3 }).to_string(),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app.get(&format!("/api/cards/{id}")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
