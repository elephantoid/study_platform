//! AI routes (`docs/API.md` §8). Registered only when `STUDY_API_TOKEN` is set, and every one
//! checks it: an open port must not hand out GPU time (`docs/AI_INTERVIEWER.md` T4).

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use serde::Serialize;

use super::{AiError, Llm};
use crate::api::AppState;
use crate::error::ApiError;
use crate::review::http::authorize;

impl From<AiError> for ApiError {
    fn from(e: AiError) -> Self {
        // The cause (which may name the model) goes to the log; the client gets the kind.
        tracing::warn!("ai: {e}");
        match e {
            AiError::Unavailable(_) => Self::AiUnavailable,
            AiError::Busy => Self::AiBusy,
            AiError::Timeout => Self::AiTimeout,
            AiError::BadOutput(_) | AiError::CutOff => Self::AiBadOutput,
            AiError::Rejected(why) => Self::InvalidBody(why),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    available: bool,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    digest: Option<String>,
    /// Hand-coding is on: `STUDY_JUDGE_SOCKET` is set and the socket exists (B2).
    judge: bool,
    /// Recorded talks can be transcribed: `STUDY_STT_PATH_SECRET` is set (C1). Whether
    /// whisper-server answers shows only when a recording is sent.
    stt: bool,
}

/// The AI client of a router that has AI routes. Those routes exist only with one.
fn llm(state: &AppState) -> Result<&Arc<Llm>, ApiError> {
    state.ai.as_ref().ok_or(ApiError::RouteNotFound)
}

/// `GET /api/ai/status`: whether the local model answers. `available: false` means the AI
/// screens fall back to self-scoring (F5).
pub async fn status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Status>, ApiError> {
    authorize(&state.review, &headers)?;
    let llm = llm(&state)?;
    let checked = llm.model().await;
    if let Err(e) = &checked {
        tracing::warn!("ai status: {e}");
    }
    Ok(Json(Status {
        available: checked.is_ok(),
        model: llm.model_name().to_owned(),
        digest: checked.ok().map(|m| m.digest),
        judge: llm.judge_socket().is_some_and(std::path::Path::exists),
        stt: llm.stt_enabled(),
    }))
}
