//! Ollama client over plain HTTP (reqwest without a TLS stack: an `https` endpoint cannot even
//! be reached). No proxy from the environment, no redirects, a response size cap.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use super::AiError;
use crate::config::{AiConfig, is_cloud_model_name};

/// Calls allowed in flight: one running, one waiting for the permit.
const MAX_IN_FLIGHT: usize = 2;
/// Largest `/api/chat` or `/api/tags` body we read.
const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
/// How long a successful `/api/tags` check is trusted before it is repeated.
const MODEL_CHECK_TTL: Duration = Duration::from_mins(1);
const TAGS_TIMEOUT: Duration = Duration::from_secs(5);
/// Context window for every call (card + rubric + turns fit with room; §1.2).
pub const NUM_CTX: u32 = 16_384;
/// Fixed sampling seed: with `temperature 0` the same prompt gives the same answer.
pub const SEED: u32 = 20_270_101;

/// What the call is for. Sets thinking, the timeout and the output cap (§2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    /// Follow-up question turn: fast, thinking off.
    Turn,
    /// Final grading: thinking on.
    Grade,
    /// Whiteboard image reading: thinking on (thinking off invented edges, §1.3).
    Read,
}

impl CallKind {
    #[must_use]
    pub fn think(self) -> bool {
        !matches!(self, Self::Turn)
    }
    #[must_use]
    pub fn timeout(self) -> Duration {
        match self {
            Self::Turn => Duration::from_mins(1),
            Self::Grade | Self::Read => Duration::from_mins(3),
        }
    }
    #[must_use]
    pub fn num_predict(self) -> u32 {
        match self {
            Self::Turn => 1024,
            // Thinking tokens count against `num_predict`, so the thinking kinds get more room.
            Self::Grade | Self::Read => 4096,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
    /// Base64 images (vision). Omitted when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
}

impl ChatMessage {
    #[must_use]
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            images: Vec::new(),
        }
    }
}

/// The checked model: its name as Ollama lists it and its content digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModelInfo {
    pub name: String,
    pub digest: String,
}

/// Result of one `/api/chat` call: the schema-valid JSON and what it cost.
#[derive(Debug, Clone)]
pub struct ChatOutput {
    pub value: Value,
    pub model: ModelInfo,
    pub prompt_tokens: u64,
    pub output_tokens: u64,
    pub elapsed: Duration,
}

/// Per-kind timeouts, overridable in tests.
#[derive(Debug, Clone, Copy)]
pub struct Timeouts {
    pub turn: Duration,
    pub long: Duration,
    pub tags: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            turn: CallKind::Turn.timeout(),
            long: CallKind::Grade.timeout(),
            tags: TAGS_TIMEOUT,
        }
    }
}

impl Timeouts {
    fn of(&self, kind: CallKind) -> Duration {
        match kind {
            CallKind::Turn => self.turn,
            CallKind::Grade | CallKind::Read => self.long,
        }
    }
}

pub struct Llm {
    http: reqwest::Client,
    base: Url,
    model: String,
    timeouts: Timeouts,
    permit: Semaphore,
    in_flight: AtomicUsize,
    checked: Mutex<Option<(ModelInfo, Instant)>>,
}

impl std::fmt::Debug for Llm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Llm")
            .field("base", &self.base.as_str())
            .field("model", &self.model)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct Tags {
    #[serde(default)]
    models: Vec<TagRow>,
}

#[derive(Deserialize)]
struct TagRow {
    #[serde(default)]
    name: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    digest: String,
    /// Set for models whose inference runs elsewhere (Ollama cloud).
    #[serde(default)]
    remote_host: Option<String>,
    #[serde(default)]
    remote_model: Option<String>,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: ChatResponseMessage,
    #[serde(default)]
    done_reason: Option<String>,
    #[serde(default)]
    prompt_eval_count: u64,
    #[serde(default)]
    eval_count: u64,
}

#[derive(Deserialize)]
struct ChatResponseMessage {
    #[serde(default)]
    content: String,
}

/// Decrements the in-flight count when a call ends, however it ends.
struct InFlight<'a>(&'a AtomicUsize);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Llm {
    /// # Errors
    ///
    /// Only if the HTTP client cannot be built.
    pub fn new(cfg: &AiConfig) -> Result<Arc<Self>, AiError> {
        Self::with_timeouts(cfg, Timeouts::default())
    }

    /// [`Llm::new`] with other timeouts (tests).
    ///
    /// # Errors
    ///
    /// Only if the HTTP client cannot be built.
    pub fn with_timeouts(cfg: &AiConfig, timeouts: Timeouts) -> Result<Arc<Self>, AiError> {
        let http = reqwest::Client::builder()
            // HTTP(S)_PROXY in the environment must not route a call off this machine.
            .no_proxy()
            // A redirect could point anywhere; the configured URL is the only destination.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| AiError::Unavailable(format!("http client: {e}")))?;
        Ok(Arc::new(Self {
            http,
            base: cfg.llm_url.clone(),
            model: cfg.llm_model.clone(),
            timeouts,
            permit: Semaphore::new(1),
            in_flight: AtomicUsize::new(0),
            checked: Mutex::new(None),
        }))
    }

    #[must_use]
    pub fn model_name(&self) -> &str {
        &self.model
    }

    fn endpoint(&self, path: &str) -> Url {
        // `base` is scheme://host:port with an empty path (config), so join only appends.
        self.base.join(path).unwrap_or_else(|_| self.base.clone())
    }

    /// Checks that the configured model is pulled and local, at most once per
    /// [`MODEL_CHECK_TTL`]. A failed check is not cached: the next call tries again.
    ///
    /// # Errors
    ///
    /// [`AiError::Unavailable`] when Ollama is down, the model is missing, or it is remote.
    pub async fn model(&self) -> Result<ModelInfo, AiError> {
        if let Some((info, at)) = self
            .checked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            && at.elapsed() < MODEL_CHECK_TTL
        {
            return Ok(info);
        }
        let res = self
            .http
            .get(self.endpoint("/api/tags"))
            .timeout(self.timeouts.tags)
            .send()
            .await
            .map_err(|e| AiError::Unavailable(format!("GET /api/tags: {}", without_url(&e))))?;
        let tags: Tags = read_json(res)
            .await
            .map_err(|e| AiError::Unavailable(format!("GET /api/tags: {e}")))?;
        let info = pick_model(&self.model, &tags)?;
        *self.checked.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((info.clone(), Instant::now()));
        Ok(info)
    }

    /// One `/api/chat` call whose answer must match `schema` (JSON Schema, also sent as
    /// Ollama's `format`). `temperature 0` and a fixed seed.
    ///
    /// # Errors
    ///
    /// [`AiError::Busy`], [`AiError::Timeout`], [`AiError::Unavailable`], or
    /// [`AiError::BadOutput`] when the answer is cut off, not JSON, or off-schema.
    pub async fn chat(
        &self,
        kind: CallKind,
        messages: &[ChatMessage],
        schema: &Value,
    ) -> Result<ChatOutput, AiError> {
        if self.in_flight.fetch_add(1, Ordering::SeqCst) >= MAX_IN_FLIGHT {
            self.in_flight.fetch_sub(1, Ordering::SeqCst);
            return Err(AiError::Busy);
        }
        let _in_flight = InFlight(&self.in_flight);
        let validator = jsonschema::validator_for(schema)
            .map_err(|e| AiError::BadOutput(format!("schema does not compile: {e}")))?;
        let timeout = self.timeouts.of(kind);
        // The waiting slot waits at most one call's time for the running call to finish.
        let _permit = tokio::time::timeout(timeout, self.permit.acquire())
            .await
            .map_err(|_| AiError::Busy)?
            .map_err(|_| AiError::Unavailable("shutting down".into()))?;
        let model = self.model().await?;
        let body = json!({
            "model": self.model,
            "messages": messages,
            "stream": false,
            "format": schema,
            "think": kind.think(),
            "options": {
                "temperature": 0,
                "seed": SEED,
                "num_ctx": NUM_CTX,
                "num_predict": kind.num_predict(),
            },
        });
        let started = Instant::now();
        let call = async {
            let res = self
                .http
                .post(self.endpoint("/api/chat"))
                .json(&body)
                .send()
                .await
                .map_err(|e| {
                    AiError::Unavailable(format!("POST /api/chat: {}", without_url(&e)))
                })?;
            if res.status() == reqwest::StatusCode::NOT_FOUND {
                // Ollama answers 404 when the model was removed after the check.
                self.forget_model();
                return Err(AiError::Unavailable("model not found".into()));
            }
            read_json::<ChatResponse>(res)
                .await
                .map_err(|e| AiError::Unavailable(format!("POST /api/chat: {e}")))
        };
        let out = tokio::time::timeout(timeout, call)
            .await
            .map_err(|_| AiError::Timeout)??;
        if out.done_reason.as_deref() == Some("length") {
            return Err(AiError::BadOutput("cut off at num_predict".into()));
        }
        let value: Value = serde_json::from_str(out.message.content.trim())
            .map_err(|e| AiError::BadOutput(format!("not JSON: {e}")))?;
        if let Some(e) = validator.iter_errors(&value).next() {
            return Err(AiError::BadOutput(format!(
                "off-schema at {}",
                e.instance_path()
            )));
        }
        Ok(ChatOutput {
            value,
            model,
            prompt_tokens: out.prompt_eval_count,
            output_tokens: out.eval_count,
            elapsed: started.elapsed(),
        })
    }

    fn forget_model(&self) {
        *self.checked.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

/// The configured model from `/api/tags`, if it is there and runs locally. Ollama lists
/// `gemma4:12b`; a configured bare `name` matches `name:latest`.
fn pick_model(wanted: &str, tags: &Tags) -> Result<ModelInfo, AiError> {
    let latest = format!("{wanted}:latest");
    let row = tags
        .models
        .iter()
        .find(|m| {
            [&m.name, &m.model]
                .iter()
                .any(|n| *n == wanted || **n == latest)
        })
        .ok_or_else(|| AiError::Unavailable(format!("model {wanted} is not pulled")))?;
    let remote = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.is_empty());
    if remote(&row.remote_host) || remote(&row.remote_model) || is_cloud_model_name(&row.name) {
        return Err(AiError::Unavailable(format!(
            "model {wanted} runs remotely (cloud); only local models are used"
        )));
    }
    if row.digest.is_empty() {
        return Err(AiError::Unavailable(format!(
            "model {wanted} has no digest"
        )));
    }
    Ok(ModelInfo {
        name: row.name.clone(),
        digest: row.digest.clone(),
    })
}

/// reqwest errors embed the URL; keep logs to the failure kind.
fn without_url(e: &reqwest::Error) -> String {
    let kind = if e.is_connect() {
        "cannot connect"
    } else if e.is_timeout() {
        "timed out"
    } else {
        "request failed"
    };
    kind.to_owned()
}

/// Reads a 2xx JSON body of at most [`MAX_RESPONSE_BYTES`].
async fn read_json<T: serde::de::DeserializeOwned>(
    mut res: reqwest::Response,
) -> Result<T, String> {
    let status = res.status();
    if !status.is_success() {
        return Err(format!("HTTP {}", status.as_u16()));
    }
    if res
        .content_length()
        .is_some_and(|n| n > MAX_RESPONSE_BYTES as u64)
    {
        return Err("response too large".into());
    }
    let mut buf = Vec::new();
    while let Some(chunk) = res.chunk().await.map_err(|e| without_url(&e))? {
        if buf.len() + chunk.len() > MAX_RESPONSE_BYTES {
            return Err("response too large".into());
        }
        buf.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&buf).map_err(|e| format!("bad JSON: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(v: Value) -> Tags {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn picks_the_local_model_and_its_digest() {
        let t = tags(json!({"models": [
            {"name": "qwen3:8b", "model": "qwen3:8b", "digest": "aaa"},
            {"name": "gemma4:12b", "model": "gemma4:12b", "digest": "6114515d63c1"},
        ]}));
        let m = pick_model("gemma4:12b", &t).unwrap();
        assert_eq!(m.digest, "6114515d63c1");
        let t = tags(json!({"models": [{"name": "mymodel:latest", "digest": "d"}]}));
        assert_eq!(pick_model("mymodel", &t).unwrap().name, "mymodel:latest");
    }

    /// Zero external calls, layer 2: a model missing from `/api/tags` or backed by a remote
    /// host is not used, even under a local-looking alias.
    #[test]
    fn refuses_missing_and_remote_models() {
        let t = tags(json!({"models": [
            {"name": "gpt-oss:120b-cloud", "digest": "c", "remote_host": "https://remote.example:443", "remote_model": "gpt-oss:120b"},
            {"name": "alias:latest", "digest": "c", "remote_host": "https://remote.example:443"},
            {"name": "sneaky:latest", "digest": "c", "remote_model": "x"},
        ]}));
        for name in ["gpt-oss:120b-cloud", "alias", "sneaky", "gemma4:12b"] {
            assert!(
                matches!(pick_model(name, &t), Err(AiError::Unavailable(_))),
                "{name}"
            );
        }
    }

    #[test]
    fn call_kinds_follow_the_memo() {
        assert!(!CallKind::Turn.think());
        assert!(CallKind::Grade.think() && CallKind::Read.think());
        assert_eq!(CallKind::Turn.timeout(), Duration::from_mins(1));
        assert_eq!(CallKind::Grade.timeout(), Duration::from_mins(3));
        assert_eq!(CallKind::Turn.num_predict(), 1024);
        assert_eq!(CallKind::Grade.num_predict(), 4096);
    }
}
