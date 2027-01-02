//! Configuration from environment variables. Defaults assume the repository root as the
//! working directory (`make -f mk/rust.mk run`). The secrets are `STUDY_API_TOKEN` and
//! `STUDY_STT_PATH_SECRET`; their `Debug` output is redacted.

use std::net::IpAddr;
use std::path::{Path, PathBuf};

use chrono::FixedOffset;
use reqwest::Url;

/// Upper bound of `STUDY_NEW_CARDS_PER_DAY` and of the queue's `newLimit`.
pub const MAX_NEW_CARDS_PER_DAY: u32 = 1000;
/// Shortest accepted `STUDY_API_TOKEN`.
pub const MIN_TOKEN_LEN: usize = 16;
/// Shortest accepted `STUDY_STT_PATH_SECRET`.
pub const MIN_STT_SECRET_LEN: usize = 16;
/// The only hosts an AI URL may name (`docs/AI_INTERVIEWER.md` §4.1). `host.docker.internal`
/// is the container's name for the host's loopback (Docker Desktop, Rancher Desktop).
pub const LOCAL_AI_HOSTS: [&str; 4] = ["127.0.0.1", "localhost", "[::1]", "host.docker.internal"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// `STUDY_CONTENT_DIR`, default `content`.
    pub content_dir: PathBuf,
    /// `STUDY_PRIVATE_CONTENT_DIR`, default `$HOME/.local/share/study-platform/private`
    /// (outside the repository). Private overlay of `questions/`; skipped when absent.
    pub private_content_dir: Option<PathBuf>,
    /// `STUDY_MANIFEST_PATH`, default `pipeline/manifests/videos.json`.
    pub manifest_path: PathBuf,
    /// `HOST`, default `127.0.0.1`. The container image sets `0.0.0.0`.
    pub host: IpAddr,
    /// `PORT`, default `8080`.
    pub port: u16,
    /// `STUDY_DB_PATH`, default `data/study.db`. The container image sets `/data/study.db`.
    pub db_path: PathBuf,
    /// `STUDY_NEW_CARDS_PER_DAY`, default 20, at most [`MAX_NEW_CARDS_PER_DAY`].
    pub new_cards_per_day: u32,
    /// `STUDY_UTC_OFFSET` (`±HH:MM`), default `+09:00`. Where "today" starts and ends.
    pub utc_offset: FixedOffset,
    /// `STUDY_API_TOKEN`. When set, write requests need `Authorization: Bearer <token>`.
    pub api_token: Option<ApiToken>,
    /// Local model servers. Used only when `api_token` is set (AI routes need it).
    pub ai: AiConfig,
}

/// Where the local model servers are. Every URL is checked by [`local_url`]: `http` only,
/// loopback (or `host.docker.internal`) only, so no setting can point a call off this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiConfig {
    /// `STUDY_LLM_URL`, default `http://127.0.0.1:11434` (Ollama).
    pub llm_url: Url,
    /// `STUDY_LLM_MODEL`, default `gemma4:12b`. Ollama cloud models are refused.
    pub llm_model: String,
    /// `STUDY_STT_URL`, default `http://127.0.0.1:8178` (whisper.cpp `whisper-server`).
    pub stt_url: Url,
    /// `STUDY_STT_PATH_SECRET`: the `--request-path` of `whisper-server`. Without it speech
    /// input is off (the server would otherwise answer any web page, `docs/AI_INTERVIEWER.md` T3).
    pub stt_path_secret: Option<SttPathSecret>,
    /// `STUDY_AI_READINESS` (`1`/`true`), default off. On: mock readiness counts AI scores
    /// only. Turn it on after the local model passed the grader eval (decision 11,
    /// `make -f mk/rust.mk ai-eval`).
    pub readiness: bool,
    /// `STUDY_JUDGE_SOCKET`: Unix socket of the hand-coding judge (`judge/judge.py`, B2). An
    /// absolute path; unset means hand-coding is off. A socket, not a URL: the judge has no
    /// network at all.
    pub judge_socket: Option<PathBuf>,
}

/// URL path segment that `whisper-server --request-path` requires. Never printed.
#[derive(Clone, PartialEq, Eq)]
pub struct SttPathSecret(String);

impl SttPathSecret {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for SttPathSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SttPathSecret(<redacted>)")
    }
}

/// An Ollama model name that runs on this machine. `…:cloud` and `…-cloud` tags (and any name
/// containing `cloud`) hand inference to Ollama's cloud, so they are refused outright.
#[must_use]
pub fn is_cloud_model_name(name: &str) -> bool {
    name.to_ascii_lowercase().contains("cloud")
}

/// Parses an AI server URL and keeps it only if it stays on this machine.
fn local_url(var: &'static str, raw: Option<String>, default: &str) -> Result<Url, ConfigError> {
    let value = raw
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.into());
    let parsed = Url::parse(&value);
    // A rejected URL may carry a secret (the STT path, a token pasted into userinfo or the
    // query): errors show only scheme://host:port.
    let shown = parsed.as_ref().map_or_else(
        |_| "<unparsable>".to_owned(),
        |u| {
            let port = u.port().map(|p| format!(":{p}")).unwrap_or_default();
            format!("{}://{}{port}", u.scheme(), u.host_str().unwrap_or(""))
        },
    );
    let err = |reason: &str| ConfigError {
        var,
        value: shown.clone(),
        reason: reason.into(),
    };
    let url = parsed.map_err(|e| err(&e.to_string()))?;
    if url.scheme() != "http" {
        return Err(err(
            "only http:// is allowed (the model servers run on this machine)",
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(err("must not carry credentials"));
    }
    if !matches!(url.path(), "" | "/") || url.query().is_some() || url.fragment().is_some() {
        return Err(err("must be scheme://host:port only"));
    }
    match url.host_str() {
        Some(h) if LOCAL_AI_HOSTS.contains(&h) => Ok(url),
        _ => Err(err(&format!(
            "host must be one of {} (no external AI calls, docs/AI_INTERVIEWER.md §4.1)",
            LOCAL_AI_HOSTS.join(", ")
        ))),
    }
}

/// Bearer token for write requests. Never printed.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiToken(String);

impl ApiToken {
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl std::fmt::Debug for ApiToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiToken(<redacted>)")
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{var}={value:?} is not valid: {reason}")]
pub struct ConfigError {
    var: &'static str,
    value: String,
    reason: String,
}

/// `+09:00`, `-05:30`, `+00:00`.
fn parse_offset(s: &str) -> Option<FixedOffset> {
    let b = s.as_bytes();
    if b.len() != 6 || b[3] != b':' {
        return None;
    }
    let sign = match b[0] {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let num = |r: std::ops::Range<usize>| -> Option<i32> {
        let part = s.get(r)?;
        part.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| part.parse().ok())?
    };
    let (h, m) = (num(1..3)?, num(4..6)?);
    if h > 14 || m > 59 {
        return None;
    }
    FixedOffset::east_opt(sign * (h * 3600 + m * 60))
}

/// The `STUDY_LLM_*`/`STUDY_STT_*` part of [`Config::from_lookup`].
fn ai_from_lookup(get: &impl Fn(&str) -> Option<String>) -> Result<AiConfig, ConfigError> {
    let llm_model = get("STUDY_LLM_MODEL")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "gemma4:12b".into());
    if is_cloud_model_name(&llm_model)
        || llm_model.len() > 200
        || !llm_model.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err(ConfigError {
            var: "STUDY_LLM_MODEL",
            value: llm_model,
            reason: "must be a local Ollama model name (cloud models are refused)".into(),
        });
    }
    let stt_path_secret = match get("STUDY_STT_PATH_SECRET").filter(|v| !v.is_empty()) {
        None => None,
        Some(v)
            if v.len() < MIN_STT_SECRET_LEN
                || !v
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') =>
        {
            return Err(ConfigError {
                var: "STUDY_STT_PATH_SECRET",
                value: "<redacted>".into(),
                reason: format!(
                    "must be at least {MIN_STT_SECRET_LEN} characters of [A-Za-z0-9_-]"
                ),
            });
        }
        Some(v) => Some(SttPathSecret(v)),
    };
    let readiness = match get("STUDY_AI_READINESS").as_deref() {
        None | Some("" | "0" | "false") => false,
        Some("1" | "true") => true,
        Some(v) => {
            return Err(ConfigError {
                var: "STUDY_AI_READINESS",
                value: v.to_owned(),
                reason: "must be 1, true, 0 or false".into(),
            });
        }
    };
    let judge_socket = match get("STUDY_JUDGE_SOCKET").filter(|v| !v.is_empty()) {
        None => None,
        Some(v) if Path::new(&v).is_absolute() && !v.contains('\0') => Some(PathBuf::from(v)),
        Some(v) => {
            return Err(ConfigError {
                var: "STUDY_JUDGE_SOCKET",
                value: v,
                reason: "must be an absolute path to the judge's Unix socket".into(),
            });
        }
    };
    Ok(AiConfig {
        readiness,
        judge_socket,
        llm_url: local_url(
            "STUDY_LLM_URL",
            get("STUDY_LLM_URL"),
            "http://127.0.0.1:11434",
        )?,
        llm_model,
        stt_url: local_url(
            "STUDY_STT_URL",
            get("STUDY_STT_URL"),
            "http://127.0.0.1:8178",
        )?,
        stt_path_secret,
    })
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    /// Testable core of [`Config::from_env`].
    ///
    /// # Panics
    ///
    /// Never: the built-in `+09:00` default is a valid offset.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        fn parse<T: std::str::FromStr>(
            var: &'static str,
            raw: Option<String>,
            default: T,
        ) -> Result<T, ConfigError>
        where
            T::Err: std::fmt::Display,
        {
            match raw {
                None => Ok(default),
                Some(value) => value.parse().map_err(|e: T::Err| ConfigError {
                    var,
                    reason: e.to_string(),
                    value,
                }),
            }
        }
        let path = |var: &str, default: &str| {
            get(var)
                .filter(|v| !v.is_empty())
                .map_or_else(|| default.into(), PathBuf::from)
        };

        let new_cards_per_day = parse(
            "STUDY_NEW_CARDS_PER_DAY",
            get("STUDY_NEW_CARDS_PER_DAY"),
            20u32,
        )?;
        if new_cards_per_day > MAX_NEW_CARDS_PER_DAY {
            return Err(ConfigError {
                var: "STUDY_NEW_CARDS_PER_DAY",
                value: new_cards_per_day.to_string(),
                reason: format!("must be between 0 and {MAX_NEW_CARDS_PER_DAY}"),
            });
        }

        let utc_offset = match get("STUDY_UTC_OFFSET").filter(|v| !v.is_empty()) {
            None => FixedOffset::east_opt(9 * 3600).expect("+09:00 is a valid offset"),
            Some(v) => parse_offset(&v).ok_or_else(|| ConfigError {
                var: "STUDY_UTC_OFFSET",
                value: v,
                reason: "expected ±HH:MM such as +09:00".into(),
            })?,
        };

        // The value is a secret: errors name the rule, never the value.
        let api_token = match get("STUDY_API_TOKEN").filter(|v| !v.is_empty()) {
            None => None,
            Some(v) if v.len() < MIN_TOKEN_LEN || !v.bytes().all(|b| b.is_ascii_graphic()) => {
                return Err(ConfigError {
                    var: "STUDY_API_TOKEN",
                    value: "<redacted>".into(),
                    reason: format!(
                        "must be at least {MIN_TOKEN_LEN} printable ASCII characters without spaces"
                    ),
                });
            }
            Some(v) => Some(ApiToken(v)),
        };

        let ai = ai_from_lookup(&get)?;

        Ok(Self {
            content_dir: path("STUDY_CONTENT_DIR", "content"),
            private_content_dir: get("STUDY_PRIVATE_CONTENT_DIR")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .or_else(|| {
                    get("HOME")
                        .filter(|h| !h.is_empty())
                        .map(|h| PathBuf::from(h).join(".local/share/study-platform/private"))
                }),
            manifest_path: path("STUDY_MANIFEST_PATH", "pipeline/manifests/videos.json"),
            host: parse("HOST", get("HOST"), IpAddr::from([127, 0, 0, 1]))?,
            port: parse("PORT", get("PORT"), 8080)?,
            db_path: path("STUDY_DB_PATH", "data/study.db"),
            new_cards_per_day,
            utc_offset,
            api_token,
            ai,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let c = Config::from_lookup(|_| None).unwrap();
        assert_eq!(c.content_dir, PathBuf::from("content"));
        assert_eq!(c.private_content_dir, None);
        assert_eq!(
            c.manifest_path,
            PathBuf::from("pipeline/manifests/videos.json")
        );
        assert_eq!(c.host, IpAddr::from([127, 0, 0, 1]));
        assert_eq!(c.port, 8080);
        assert_eq!(c.db_path, PathBuf::from("data/study.db"));
        assert_eq!(c.new_cards_per_day, 20);
        assert_eq!(c.utc_offset.local_minus_utc(), 9 * 3600);
        assert!(c.api_token.is_none());
        assert_eq!(c.ai.llm_url.as_str(), "http://127.0.0.1:11434/");
        assert_eq!(c.ai.llm_model, "gemma4:12b");
        assert_eq!(c.ai.stt_url.as_str(), "http://127.0.0.1:8178/");
        assert!(c.ai.stt_path_secret.is_none());
    }

    fn ai_url(var: &'static str, v: &str) -> Result<Config, ConfigError> {
        let v = v.to_owned();
        Config::from_lookup(move |k| (k == var).then(|| v.clone()))
    }

    #[test]
    fn cloud_and_odd_model_names_are_refused() {
        for bad in [
            "gpt-oss:120b-cloud",
            "qwen3-coder:480b-cloud",
            "gemma4:cloud",
            "x:CLOUD",
            "a b",
        ] {
            assert!(ai_url("STUDY_LLM_MODEL", bad).is_err(), "{bad}");
        }
        let c = ai_url("STUDY_LLM_MODEL", "qwen3:8b").unwrap();
        assert_eq!(c.ai.llm_model, "qwen3:8b");
    }

    #[test]
    fn judge_socket_is_an_absolute_path() {
        assert!(
            Config::from_lookup(|_| None)
                .unwrap()
                .ai
                .judge_socket
                .is_none()
        );
        assert!(ai_url("STUDY_JUDGE_SOCKET", "run/judge.sock").is_err());
        let c = ai_url("STUDY_JUDGE_SOCKET", "/run/judge/judge.sock").unwrap();
        assert_eq!(
            c.ai.judge_socket.as_deref(),
            Some(Path::new("/run/judge/judge.sock"))
        );
    }

    #[test]
    fn stt_secret_is_checked_and_redacted() {
        for bad in [
            "short",
            "has space in it 1234",
            "slash/is/not/allowed/x",
            "ünicode-secret-1234",
        ] {
            let e = ai_url("STUDY_STT_PATH_SECRET", bad)
                .unwrap_err()
                .to_string();
            assert!(!e.contains(bad), "{e}");
        }
        let c = ai_url("STUDY_STT_PATH_SECRET", "test-stt-path-secret-fixture").unwrap();
        assert_eq!(
            c.ai.stt_path_secret.as_ref().unwrap().as_str(),
            "test-stt-path-secret-fixture"
        );
        assert!(!format!("{c:?}").contains("fixture"));
    }

    #[test]
    fn overrides() {
        let c = Config::from_lookup(|k| match k {
            "STUDY_CONTENT_DIR" => Some("/app/content".into()),
            "HOME" => Some("/home/u".into()),
            "HOST" => Some("0.0.0.0".into()),
            "PORT" => Some("3001".into()),
            "STUDY_DB_PATH" => Some("/data/study.db".into()),
            "STUDY_NEW_CARDS_PER_DAY" => Some("0".into()),
            "STUDY_UTC_OFFSET" => Some("-05:30".into()),
            "STUDY_API_TOKEN" => Some("0123456789abcdef".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(c.content_dir, PathBuf::from("/app/content"));
        assert_eq!(
            c.private_content_dir,
            Some(PathBuf::from("/home/u/.local/share/study-platform/private"))
        );
        assert_eq!(c.host, IpAddr::from([0, 0, 0, 0]));
        assert_eq!(c.port, 3001);
        assert_eq!(c.db_path, PathBuf::from("/data/study.db"));
        assert_eq!(c.new_cards_per_day, 0);
        assert_eq!(c.utc_offset.local_minus_utc(), -(5 * 3600 + 30 * 60));
        assert_eq!(c.api_token.unwrap().as_bytes(), b"0123456789abcdef");
    }

    #[test]
    fn rejects_bad_port() {
        let e = Config::from_lookup(|k| (k == "PORT").then(|| "99999".into())).unwrap_err();
        assert!(e.to_string().starts_with("PORT="));
    }

    #[test]
    fn rejects_bad_offsets_and_limits() {
        for bad in ["9", "+9:00", "09:00", "+09:0", "+15:00", "+09:60", "+0a:00"] {
            let r = Config::from_lookup(|k| (k == "STUDY_UTC_OFFSET").then(|| bad.into()));
            assert!(r.is_err(), "{bad}");
        }
        let r = Config::from_lookup(|k| (k == "STUDY_NEW_CARDS_PER_DAY").then(|| "1001".into()));
        assert!(r.is_err());
    }

    #[test]
    fn short_token_is_rejected_without_echoing_it() {
        let e = Config::from_lookup(|k| (k == "STUDY_API_TOKEN").then(|| "short-secret".into()))
            .unwrap_err()
            .to_string();
        assert!(e.starts_with("STUDY_API_TOKEN="), "{e}");
        assert!(!e.contains("short-secret"), "{e}");
    }

    #[test]
    fn empty_token_disables_auth_and_debug_redacts() {
        let c = Config::from_lookup(|k| (k == "STUDY_API_TOKEN").then(String::new)).unwrap();
        assert!(c.api_token.is_none());
        let c = Config::from_lookup(|k| (k == "STUDY_API_TOKEN").then(|| "x".repeat(32))).unwrap();
        assert!(!format!("{c:?}").contains("xxxx"));
    }
}
