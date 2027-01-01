//! Local AI client against a fake Ollama on 127.0.0.1 (`docs/AI_INTERVIEWER.md` §4.1, §2.3).
//! CI has no model; these tests pin the request shape, the model check and the limits.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use study_server::ai::ollama::Timeouts;
use study_server::ai::{AiError, CallKind, ChatMessage, Llm, Role};
use study_server::config::Config;
use study_server::content::{self, Store};
use tower::ServiceExt;

const TOKEN: &str = "test-token-0123456789";

fn cfg_with(var: &'static str, v: &str) -> Result<Config, study_server::config::ConfigError> {
    let v = v.to_owned();
    Config::from_lookup(move |k| (k == var).then(|| v.clone()))
}

/// Zero external calls, layer 1 (`docs/AI_INTERVIEWER.md` §4.1): no setting can name a
/// paid provider or any host off this machine.
#[test]
fn ai_urls_must_stay_on_this_machine() {
    for var in ["STUDY_LLM_URL", "STUDY_STT_URL"] {
        for bad in [
            "https://api.anthropic.com",
            "https://api.openai.com/v1",
            "https://generativelanguage.googleapis.com",
            "https://ai-gateway.vercel.sh",
            "http://10.0.0.5:11434",
            "http://192.168.0.10:11434",
            "http://ollama.com",
            "https://127.0.0.1:11434",
            "http://localhost.evil.example:11434",
            "http://127.0.0.1.nip.io:11434",
            "http://user:pw@127.0.0.1:11434",
            "http://127.0.0.1@evil.example",
            "http://127.0.0.1:11434/v1",
            "http://127.0.0.1:11434?x=1",
            "file:///etc/passwd",
            "127.0.0.1:11434",
        ] {
            let e = cfg_with(var, bad).expect_err(bad).to_string();
            assert!(e.starts_with(var), "{e}");
        }
        for good in [
            "http://127.0.0.1:11434",
            "http://localhost:11434/",
            "http://[::1]:8178",
            "http://host.docker.internal:11434",
        ] {
            assert!(cfg_with(var, good).is_ok(), "{good}");
        }
    }
}

#[derive(Clone, Copy)]
enum Reply {
    Ok,
    OffSchema,
    NotJson,
    CutOff,
    Slow(u64),
}

#[derive(Clone)]
struct Fake {
    tags: Value,
    reply: Reply,
    seen: Arc<Mutex<Vec<(String, Value)>>>,
}

async fn fake_tags(State(f): State<Fake>, headers: HeaderMap) -> Json<Value> {
    record(&f, &headers, Value::Null);
    Json(f.tags.clone())
}

async fn fake_chat(State(f): State<Fake>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    record(&f, &headers, body);
    let content = match f.reply {
        Reply::Ok | Reply::CutOff => r#"{"question":"왜 그렇게 나눴나요?"}"#,
        Reply::Slow(ms) => {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            r#"{"question":"느린 답"}"#
        }
        Reply::OffSchema => r#"{"q":1}"#,
        Reply::NotJson => "질문: 왜요?",
    };
    let done_reason = if matches!(f.reply, Reply::CutOff) {
        "length"
    } else {
        "stop"
    };
    Json(json!({
        "model": "gemma4:12b",
        "message": {"role": "assistant", "content": content, "thinking": "…"},
        "done": true,
        "done_reason": done_reason,
        "prompt_eval_count": 321,
        "eval_count": 12,
    }))
    .into_response()
}

fn record(f: &Fake, headers: &HeaderMap, body: Value) {
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    f.seen.lock().unwrap().push((host, body));
}

fn local_tags() -> Value {
    json!({"models": [
        {"name": "qwen3:8b", "model": "qwen3:8b", "digest": "500a1f067a9f"},
        {"name": "gemma4:12b", "model": "gemma4:12b", "digest": "6114515d63c1"},
    ]})
}

async fn serve(router: Router) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    addr
}

async fn fake_ollama(tags: Value, reply: Reply) -> (SocketAddr, Fake) {
    let fake = Fake {
        tags,
        reply,
        seen: Arc::default(),
    };
    let app = Router::new()
        .route("/api/tags", get(fake_tags))
        .route("/api/chat", post(fake_chat))
        .with_state(fake.clone());
    (serve(app).await, fake)
}

fn config(llm_url: &str, token: bool) -> Config {
    let url = llm_url.to_owned();
    Config::from_lookup(move |k| match k {
        "STUDY_LLM_URL" => Some(url.clone()),
        "STUDY_API_TOKEN" if token => Some(TOKEN.into()),
        _ => None,
    })
    .unwrap()
}

fn llm(addr: SocketAddr, timeouts: Timeouts) -> Arc<Llm> {
    Llm::with_timeouts(&config(&format!("http://{addr}"), false).ai, timeouts).unwrap()
}

fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {"question": {"type": "string", "minLength": 1}},
        "required": ["question"],
        "additionalProperties": false,
    })
}

fn messages() -> Vec<ChatMessage> {
    vec![
        ChatMessage::new(Role::System, "카드 필드만 근거로 꼬리질문을 고른다."),
        ChatMessage::new(Role::User, "답: 샤딩 키는 user_id 로 나눕니다."),
    ]
}

#[tokio::test]
async fn chat_sends_a_local_structured_request_and_validates_the_answer() {
    let (addr, fake) = fake_ollama(local_tags(), Reply::Ok).await;
    let out = llm(addr, Timeouts::default())
        .chat(CallKind::Turn, &messages(), &schema())
        .await
        .unwrap();
    assert_eq!(out.value, json!({"question": "왜 그렇게 나눴나요?"}));
    assert_eq!(out.model.digest, "6114515d63c1");
    assert_eq!((out.prompt_tokens, out.output_tokens), (321, 12));

    let seen = fake.seen.lock().unwrap().clone();
    // Zero external calls, layer 4: every request the client made reached loopback.
    for (host, _) in &seen {
        assert_eq!(host, &addr.to_string());
    }
    let body = &seen.last().unwrap().1;
    assert_eq!(body["model"], "gemma4:12b");
    assert_eq!(body["stream"], false);
    assert_eq!(body["think"], false);
    assert_eq!(body["format"], schema());
    assert_eq!(body["options"]["temperature"], 0);
    assert_eq!(body["options"]["num_ctx"], 16_384);
    assert_eq!(body["options"]["num_predict"], 1024);
    assert!(body["options"]["seed"].is_u64());
    assert_eq!(body["messages"][0]["role"], "system");
    assert!(body["messages"][0].get("images").is_none());
}

#[tokio::test]
async fn grading_thinks_and_gets_more_room() {
    let (addr, fake) = fake_ollama(local_tags(), Reply::Ok).await;
    llm(addr, Timeouts::default())
        .chat(CallKind::Grade, &messages(), &schema())
        .await
        .unwrap();
    let body = fake.seen.lock().unwrap().last().unwrap().1.clone();
    assert_eq!(body["think"], true);
    assert_eq!(body["options"]["num_predict"], 4096);
}

#[tokio::test]
async fn unusable_answers_score_nothing() {
    for reply in [Reply::OffSchema, Reply::NotJson, Reply::CutOff] {
        let (addr, _) = fake_ollama(local_tags(), reply).await;
        let r = llm(addr, Timeouts::default())
            .chat(CallKind::Turn, &messages(), &schema())
            .await;
        assert!(matches!(r, Err(AiError::BadOutput(_))), "{r:?}");
    }
}

/// Zero external calls, layer 2: a cloud model (or a local alias of one) and a model that is
/// not pulled are never called.
#[tokio::test]
async fn remote_or_missing_models_are_not_called() {
    let remote = json!({"models": [
        {"name": "gemma4:12b", "model": "gemma4:12b", "digest": "c0ffee",
         "remote_host": "https://ollama.com:443", "remote_model": "gemma4:12b"},
    ]});
    for tags in [remote, json!({"models": []})] {
        let (addr, fake) = fake_ollama(tags, Reply::Ok).await;
        let r = llm(addr, Timeouts::default())
            .chat(CallKind::Turn, &messages(), &schema())
            .await;
        assert!(matches!(r, Err(AiError::Unavailable(_))), "{r:?}");
        assert!(
            fake.seen.lock().unwrap().iter().all(|(_, b)| b.is_null()),
            "/api/chat must not be called"
        );
    }
}

#[tokio::test]
async fn down_server_is_unavailable() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let r = llm(addr, Timeouts::default()).model().await;
    assert!(matches!(r, Err(AiError::Unavailable(_))), "{r:?}");
}

/// A redirect could send the call anywhere; it is treated as a failure, not followed.
#[tokio::test]
async fn redirects_are_not_followed() {
    let app = Router::new().route(
        "/api/tags",
        get(|| async {
            (
                StatusCode::FOUND,
                [(header::LOCATION, "http://example.com/api/tags")],
            )
        }),
    );
    let addr = serve(app).await;
    let r = llm(addr, Timeouts::default()).model().await;
    match r {
        Err(AiError::Unavailable(m)) => assert!(m.contains("302"), "{m}"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn slow_calls_time_out() {
    let (addr, _) = fake_ollama(local_tags(), Reply::Slow(2_000)).await;
    let t = Timeouts {
        turn: Duration::from_millis(200),
        ..Timeouts::default()
    };
    let r = llm(addr, t)
        .chat(CallKind::Turn, &messages(), &schema())
        .await;
    assert!(matches!(r, Err(AiError::Timeout)), "{r:?}");
}

/// One call runs, one waits, the third is refused at once (§2.3).
#[tokio::test]
async fn one_running_one_waiting_then_busy() {
    let (addr, _) = fake_ollama(local_tags(), Reply::Slow(400)).await;
    let llm = llm(addr, Timeouts::default());
    llm.model().await.unwrap();
    let call = |l: Arc<Llm>| async move { l.chat(CallKind::Turn, &messages(), &schema()).await };
    let a = tokio::spawn(call(llm.clone()));
    let b = tokio::spawn(call(llm.clone()));
    tokio::time::sleep(Duration::from_millis(100)).await;
    let c = call(llm.clone()).await;
    assert!(matches!(c, Err(AiError::Busy)), "{c:?}");
    assert!(a.await.unwrap().is_ok());
    assert!(b.await.unwrap().is_ok());
    // Slots are released: the next call goes through.
    assert!(call(llm).await.is_ok());
}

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

fn app(llm_url: &str, token: bool) -> Router {
    let cfg = config(llm_url, token);
    let review = study_server::review::Review::new(
        study_server::review::Db::open_in_memory().unwrap(),
        20,
        cfg.utc_offset,
        cfg.api_token.clone(),
        Arc::new(chrono::Utc::now),
    );
    let llm = Llm::new(&cfg.ai).unwrap();
    study_server::api::router_with_ai(store(), Arc::new(review), Some(llm))
}

async fn get_status(app: Router, bearer: Option<&str>) -> (StatusCode, Value) {
    let mut req = Request::get("/api/ai/status");
    if let Some(b) = bearer {
        req = req.header(header::AUTHORIZATION, format!("Bearer {b}"));
    }
    let res = app.oneshot(req.body(Body::empty()).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// Decision 7: without `STUDY_API_TOKEN` the AI routes do not exist; with it they need it.
#[tokio::test]
async fn ai_routes_exist_only_with_a_token_and_require_it() {
    let (addr, _) = fake_ollama(local_tags(), Reply::Ok).await;
    let url = format!("http://{addr}");

    let (s, body) = get_status(app(&url, false), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");

    let (s, body) = get_status(app(&url, true), None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHORIZED");
    let (s, _) = get_status(app(&url, true), Some("wrong-token-0123456789")).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    let (s, body) = get_status(app(&url, true), Some(TOKEN)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        body,
        json!({"available": true, "model": "gemma4:12b", "digest": "6114515d63c1"})
    );
}

#[tokio::test]
async fn status_reports_unavailable_without_leaking_why() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let (s, body) = get_status(app(&format!("http://{addr}"), true), Some(TOKEN)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(body, json!({"available": false, "model": "gemma4:12b"}));
}

/// Against the real local Ollama (`cargo test --test ai -- --ignored`). Not run in CI.
#[tokio::test]
#[ignore = "needs a local Ollama with gemma4:12b"]
async fn real_local_model_answers_in_schema() {
    let cfg = Config::from_lookup(|_| None).unwrap();
    let out = Llm::new(&cfg.ai)
        .unwrap()
        .chat(CallKind::Turn, &messages(), &schema())
        .await
        .unwrap();
    assert!(
        out.value["question"]
            .as_str()
            .is_some_and(|q| !q.is_empty())
    );
    eprintln!("{} {:?} {}", out.model.digest, out.elapsed, out.value);
}
