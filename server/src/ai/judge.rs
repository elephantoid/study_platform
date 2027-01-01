//! Client of the hand-coding judge (`judge/judge.py`, `docs/AI_INTERVIEWER.md` §5.4 B2).
//!
//! The judge listens on a Unix socket only: its container has no network, so there is no URL to
//! pin. One JSON line out (`{code, tests}`), one JSON line back. Correctness comes from here, never
//! from the model: the model only sees this result as context.

use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use crate::error::ApiError;

/// Longest candidate code (bytes), the same bound as one answer.
pub const MAX_CODE_BYTES: usize = 8192;
/// The judge's own wall limit is 10 s; this covers start-up and the hidden test file.
const CALL_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_REPLY_BYTES: u64 = 64 * 1024;

/// What the hidden tests said. Shown to the candidate and, as context, to the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct JudgeResult {
    pub passed: u32,
    pub total: u32,
    pub timed_out: bool,
    #[serde(default)]
    pub elapsed_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compile_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_failure: Option<FirstFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FirstFailure {
    pub index: u32,
    pub input: String,
    pub expected: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl JudgeResult {
    /// The result as the model reads it (Korean, one fact per line).
    #[must_use]
    pub fn summary_ko(&self) -> String {
        let mut out = format!("숨은 테스트 {}/{} 통과", self.passed, self.total);
        if self.timed_out {
            out.push_str("\n시간 초과 (CPU 5초·벽시계 10초)");
        }
        if let Some(e) = &self.compile_error {
            let _ = write!(out, "\n실행 전 오류: {e}");
        }
        if let Some(f) = &self.first_failure {
            let _ = write!(
                out,
                "\n첫 실패 (사례 {}): 입력 {} / 기대 {}",
                f.index + 1,
                f.input,
                f.expected
            );
            if let Some(a) = &f.actual {
                let _ = write!(out, " / 실제 {a}");
            }
            if let Some(e) = &f.error {
                let _ = write!(out, " / 오류 {e}");
            }
        }
        out
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    result: Option<JudgeResult>,
    error: Option<String>,
}

/// Runs `code` against a hidden test file.
///
/// # Errors
///
/// [`ApiError::JudgeBusy`] while another run is going, [`ApiError::JudgeUnavailable`] when the
/// socket does not answer, the reply is not a result, or the judge refused the hidden test (the
/// cause is logged, the code is not).
pub async fn run(socket: &Path, code: &str, tests: &str) -> Result<JudgeResult, ApiError> {
    let call = async {
        let mut stream = UnixStream::connect(socket).await?;
        let mut line = serde_json::to_vec(&serde_json::json!({ "code": code, "tests": tests }))?;
        line.push(b'\n');
        stream.write_all(&line).await?;
        stream.shutdown().await?;
        let mut reply = Vec::new();
        stream.take(MAX_REPLY_BYTES).read_to_end(&mut reply).await?;
        Ok::<_, std::io::Error>(reply)
    };
    let reply = match tokio::time::timeout(CALL_TIMEOUT, call).await {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            tracing::warn!("judge: {e}");
            return Err(ApiError::JudgeUnavailable);
        }
        Err(_) => {
            tracing::warn!("judge: no answer in {CALL_TIMEOUT:?}");
            return Err(ApiError::JudgeUnavailable);
        }
    };
    match serde_json::from_slice::<Reply>(&reply) {
        Ok(Reply {
            result: Some(r), ..
        }) if r.passed <= r.total => Ok(r),
        Ok(Reply { error: Some(e), .. }) if e == "busy" => Err(ApiError::JudgeBusy),
        Ok(Reply { error: Some(e), .. }) => {
            tracing::warn!("judge refused: {e}");
            Err(ApiError::JudgeUnavailable)
        }
        _ => {
            tracing::warn!("judge: unreadable reply ({} bytes)", reply.len());
            Err(ApiError::JudgeUnavailable)
        }
    }
}
