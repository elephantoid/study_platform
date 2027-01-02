//! Ollama client over plain HTTP (reqwest without a TLS stack: an `https` endpoint cannot even
//! be reached). No proxy from the environment, no redirects, a response size cap, and a
//! resolver that only returns addresses on this machine.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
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
            // Worst case must end inside the turn call deadline, or a long answer ends in 504
            // before the cut-off fallback: prompt processing + num_predict / slowest rate.
            // The deadline is `CallKind::Turn.timeout()`, 60 s, in every deployment (no env
            // override). Production's 130 s is the web's whole-turn wait
            // (`lib/interview/ai-api.ts`: up to 60 s queued for the permit + 60 s call + slack);
            // it does not give the call more time.
            // Measured (gemma4:12b, schema with `maxItems`, Sentinel #115): prompts up to
            // 7,950 tokens take 6.0 s, generation runs 34.3-40 tokens/s, turn outputs reach
            // 1,410 tokens. 6.0 s + 1,700 / 34.3 ≈ 55.6 s (2048 gave ≈ 65.7 s). A longer
            // answer is cut and falls back to code questions (`AiError::CutOff`).
            Self::Turn => 1700,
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
    /// Hand-coding judge socket (`STUDY_JUDGE_SOCKET`), if configured.
    judge: Option<std::path::PathBuf>,
    /// whisper-server (`STUDY_STT_URL`) and its secret request path. No secret, no speech.
    stt: Url,
    stt_secret: Option<crate::config::SttPathSecret>,
    /// One recording uploads at a time: each holds up to 12 MiB until it is transcribed.
    pub(crate) upload: Semaphore,
    /// One presentation evaluation at a time (the GPU runs one call anyway), so two requests
    /// for the same talk cannot both call the model: the second finds the stored result.
    pub(crate) evaluating: tokio::sync::Mutex<()>,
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
    done: bool,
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

/// May `addr`, returned by DNS for `name`, be connected to? `localhost` must be loopback.
/// `host.docker.internal` is the container runtime's name for the host: loopback or a private
/// (RFC 1918, IPv6 ULA or link-local) address, never a public one. Other names are refused;
/// config never lets them through, this is the second lock.
#[must_use]
pub fn resolved_addr_is_local(name: &str, addr: IpAddr) -> bool {
    let private = match addr {
        IpAddr::V4(a) => a.is_private() || a.is_link_local(),
        IpAddr::V6(a) => a.is_unique_local() || a.is_unicast_link_local(),
    };
    match name.to_ascii_lowercase().as_str() {
        "localhost" => addr.is_loopback(),
        "host.docker.internal" => addr.is_loopback() || private,
        _ => false,
    }
}

/// DNS for the AI client: the system resolver, filtered by [`resolved_addr_is_local`]. A name
/// that resolves to anything else fails to connect instead of sending a prompt off-machine.
struct LocalOnlyResolver;

impl reqwest::dns::Resolve for LocalOnlyResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await?
                .filter(|a| resolved_addr_is_local(&host, a.ip()))
                .collect();
            if addrs.is_empty() {
                return Err(format!("{host} does not resolve to a local address").into());
            }
            Ok(Box::new(addrs.into_iter()) as reqwest::dns::Addrs)
        })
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
            .dns_resolver(Arc::new(LocalOnlyResolver))
            .build()
            .map_err(|e| AiError::Unavailable(format!("http client: {e}")))?;
        Ok(Arc::new(Self {
            http,
            base: cfg.llm_url.clone(),
            model: cfg.llm_model.clone(),
            timeouts,
            permit: Semaphore::new(1),
            in_flight: AtomicUsize::new(0),
            judge: cfg.judge_socket.clone(),
            stt: cfg.stt_url.clone(),
            stt_secret: cfg.stt_path_secret.clone(),
            upload: Semaphore::new(1),
            evaluating: tokio::sync::Mutex::new(()),
        }))
    }

    /// Where the hand-coding judge listens, if hand-coding is on.
    #[must_use]
    pub fn judge_socket(&self) -> Option<&std::path::Path> {
        self.judge.as_deref()
    }

    /// Speech input is on (`STUDY_STT_PATH_SECRET` is set; whisper-server refuses other paths).
    #[must_use]
    pub fn stt_enabled(&self) -> bool {
        self.stt_secret.is_some()
    }

    /// Transcribes a recording with segment timestamps (`stt.rs`). Takes the same slot as a
    /// chat call: both run on this Mac's GPU.
    ///
    /// # Errors
    ///
    /// [`AiError::Unavailable`] without a secret or when whisper-server is down,
    /// [`AiError::Busy`], [`AiError::Timeout`], or [`AiError::BadOutput`] when the reply has
    /// no timestamps.
    pub async fn transcribe(
        &self,
        audio: &[u8],
        kind: &str,
    ) -> Result<super::stt::Transcript, AiError> {
        let secret = self
            .stt_secret
            .as_ref()
            .ok_or_else(|| AiError::Unavailable("STUDY_STT_PATH_SECRET is not set".into()))?;
        let _slot = self.admit().ok_or(AiError::Busy)?;
        let timeout = self.timeouts.long;
        let _permit = tokio::time::timeout(timeout, self.permit.acquire())
            .await
            .map_err(|_| AiError::Timeout)?
            .map_err(|_| AiError::Unavailable("shutting down".into()))?;
        let (content_type, body) = super::stt::multipart(audio, kind);
        // `stt` is scheme://host:port (config); the secret is [A-Za-z0-9_-] only.
        let url = self
            .stt
            .join(&format!("/{}/inference", secret.as_str()))
            .map_err(|_| AiError::Unavailable("bad STT URL".into()))?;
        let call = async {
            let res = self
                .http
                .post(url)
                .header(reqwest::header::CONTENT_TYPE, content_type)
                .body(body)
                .send()
                .await
                // Never the URL: it carries the secret path.
                .map_err(|e| {
                    AiError::Unavailable(format!("POST <stt>/inference: {}", without_url(&e)))
                })?;
            if res.status().is_server_error() || res.status().is_client_error() {
                return Err(stt_refusal(res).await);
            }
            read_bytes(res)
                .await
                .map_err(|e| AiError::Unavailable(format!("POST <stt>/inference: {e}")))
        };
        let bytes = tokio::time::timeout(timeout, call)
            .await
            .map_err(|_| AiError::Timeout)??;
        super::stt::parse_verbose(&bytes).map_err(AiError::BadOutput)
    }

    #[must_use]
    pub fn model_name(&self) -> &str {
        &self.model
    }

    fn endpoint(&self, path: &str) -> Url {
        // `base` is scheme://host:port with an empty path (config), so join only appends.
        self.base.join(path).unwrap_or_else(|_| self.base.clone())
    }

    /// Checks that the configured model is pulled and local. Not cached: every chat checks
    /// right before it calls, so a tag swapped to a cloud alias is caught (a local `/api/tags`
    /// costs milliseconds). The host also runs Ollama with cloud features off (`docs/SELF_HOSTING.md`).
    ///
    /// # Errors
    ///
    /// [`AiError::Unavailable`] when Ollama is down, the model is missing, or it is remote.
    pub async fn model(&self) -> Result<ModelInfo, AiError> {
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
        pick_model(&self.model, &tags)
    }

    /// Takes one of [`MAX_IN_FLIGHT`] slots, or `None` when all are taken. Never counts a
    /// refused caller, so a burst of refusals cannot make a free slot look taken.
    fn admit(&self) -> Option<InFlight<'_>> {
        self.in_flight
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                (n < MAX_IN_FLIGHT).then_some(n + 1)
            })
            .ok()
            .map(|_| InFlight(&self.in_flight))
    }

    /// One `/api/chat` call whose answer must match `schema` (JSON Schema, also sent as
    /// Ollama's `format`). `temperature 0` and a fixed seed.
    ///
    /// # Errors
    ///
    /// [`AiError::Busy`], [`AiError::Timeout`], [`AiError::Unavailable`],
    /// [`AiError::CutOff`] when the answer hit `num_predict` or is empty, or [`AiError::BadOutput`] when
    /// it is not JSON or off-schema.
    pub async fn chat(
        &self,
        kind: CallKind,
        messages: &[ChatMessage],
        schema: &Value,
    ) -> Result<ChatOutput, AiError> {
        let _slot = self.admit().ok_or(AiError::Busy)?;
        let validator = jsonschema::validator_for(schema)
            .map_err(|e| AiError::BadOutput(format!("schema does not compile: {e}")))?;
        let timeout = self.timeouts.of(kind);
        // The waiting slot waits at most one call's time for the running call to finish.
        let _permit = tokio::time::timeout(timeout, self.permit.acquire())
            .await
            .map_err(|_| AiError::Timeout)?
            .map_err(|_| AiError::Unavailable("shutting down".into()))?;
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
        // One deadline for the model check and the call together.
        let call = async {
            let model = self.model().await?;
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
                return Err(AiError::Unavailable("model not found".into()));
            }
            let out = read_json::<ChatResponse>(res)
                .await
                .map_err(|e| AiError::Unavailable(format!("POST /api/chat: {e}")))?;
            Ok((model, out))
        };
        let (model, out) = tokio::time::timeout(timeout, call)
            .await
            .map_err(|_| AiError::Timeout)??;
        if !out.done {
            return Err(AiError::BadOutput(
                "answer not finished (done: false)".into(),
            ));
        }
        // An empty answer that ended normally is no JSON either, and the same input gives it
        // again: it gets the cut-off fallback, not a retry (Sentinel #115 N-3).
        if out.done_reason.as_deref() == Some("length") || out.message.content.trim().is_empty() {
            return Err(AiError::CutOff);
        }
        let value: Value = serde_json::from_str(out.message.content.trim())
            .map_err(|e| AiError::BadOutput(format!("not JSON: {}", json_error(&e))))?;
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
async fn read_json<T: serde::de::DeserializeOwned>(res: reqwest::Response) -> Result<T, String> {
    let buf = read_bytes(res).await?;
    serde_json::from_slice(&buf).map_err(|e| format!("bad JSON: {}", json_error(&e)))
}

/// Reads a 2xx body of at most [`MAX_RESPONSE_BYTES`].
/// whisper-server answers 500 `{"error": "FFmpeg conversion failed."}` (or "failed to read …")
/// for a recording it cannot decode: that is the input, not the service.
async fn stt_refusal(mut res: reqwest::Response) -> AiError {
    let status = res.status().as_u16();
    let mut body = Vec::new();
    while let Ok(Some(chunk)) = res.chunk().await {
        body.extend_from_slice(&chunk);
        if body.len() > 4096 {
            break;
        }
    }
    let text = String::from_utf8_lossy(&body).to_lowercase();
    if text.contains("conversion failed") || text.contains("failed to read") {
        AiError::Rejected("the recording could not be decoded".into())
    } else {
        AiError::Unavailable(format!("POST <stt>/inference: HTTP {status}"))
    }
}

async fn read_bytes(mut res: reqwest::Response) -> Result<Vec<u8>, String> {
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
    Ok(buf)
}

/// Where JSON broke, without serde's message: it can quote the (private) text it choked on.
fn json_error(e: &serde_json::Error) -> String {
    format!(
        "{:?} error at line {} column {}",
        e.classify(),
        e.line(),
        e.column()
    )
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

    /// Zero external calls: a name that DNS (or a tampered hosts file) points off-machine
    /// is not connected to.
    #[test]
    fn resolver_keeps_only_local_addresses() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        for (name, addr, ok) in [
            ("localhost", "127.0.0.1", true),
            ("localhost", "::1", true),
            ("LOCALHOST", "127.0.0.1", true),
            ("localhost", "192.168.5.2", false),
            ("localhost", "93.184.215.14", false),
            ("host.docker.internal", "192.168.5.2", true),
            ("host.docker.internal", "192.168.65.254", true),
            ("host.docker.internal", "10.0.2.2", true),
            ("host.docker.internal", "fd00::2", true),
            ("host.docker.internal", "93.184.215.14", false),
            ("host.docker.internal", "2606:2800:220:1::", false),
            ("evil.example", "127.0.0.1", false),
        ] {
            assert_eq!(resolved_addr_is_local(name, ip(addr)), ok, "{name} {addr}");
        }
    }

    #[test]
    fn call_kinds_follow_the_memo() {
        assert!(!CallKind::Turn.think());
        assert!(CallKind::Grade.think() && CallKind::Read.think());
        assert_eq!(CallKind::Turn.timeout(), Duration::from_mins(1));
        assert_eq!(CallKind::Grade.timeout(), Duration::from_mins(3));
        assert_eq!(CallKind::Turn.num_predict(), 1700);
        assert_eq!(CallKind::Grade.num_predict(), 4096);
    }
}
