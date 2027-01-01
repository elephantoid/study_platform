//! API errors. Every error response is `{ "error": { "code", "message" } }` (CONTRACT §4).
//! Messages are written for clients: they name what was wrong with the request and never
//! carry paths, internal state or upstream error text.

use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("card '{0}' not found")]
    CardNotFound(String),
    #[error("card id must match ^[a-z0-9]+(-[a-z0-9]+)*$ and be at most 80 characters")]
    InvalidId,
    #[error("{0}")]
    InvalidQuery(String),
    #[error("no route for this path")]
    RouteNotFound,
    #[error("method not allowed")]
    MethodNotAllowed,
    #[error("{0}")]
    InvalidBody(String),
    #[error("this write needs 'Authorization: Bearer <STUDY_API_TOKEN>'")]
    Unauthorized,
    #[error("request body is larger than 1 KiB")]
    PayloadTooLarge,
    #[error("request body must be application/json")]
    UnsupportedMediaType,
    /// Details go to the server log only ([`ApiError::storage`]).
    #[error("review storage is unavailable")]
    Storage,
    /// Open (서술형) cards need the model grader, which is not wired yet (docs/GRADER.md).
    #[error("this card type cannot be graded yet")]
    GraderUnavailable,
    #[error("mock session not found")]
    MockSessionNotFound,
    /// A mock write that conflicts with the session's state (`code`, message).
    #[error("{1}")]
    MockConflict(&'static str, &'static str),
    /// The local model server is down, or the model is missing or remote (docs/API.md §8).
    #[error("the local AI model is unavailable; continue with self-scoring")]
    AiUnavailable,
    #[error("the local AI model is busy; try again in a minute")]
    AiBusy,
    #[error("the local AI model took too long; nothing was scored")]
    AiTimeout,
    #[error("the local AI model gave an unusable answer; nothing was scored")]
    AiBadOutput,
    #[error("AI session not found")]
    AiSessionNotFound,
    /// Hand-coding is off (no `STUDY_JUDGE_SOCKET`) or the judge does not answer (B2).
    #[error("the code judge is unavailable")]
    JudgeUnavailable,
    #[error("the code judge is running another submission; try again in a few seconds")]
    JudgeBusy,
    /// An AI session write that conflicts with its state (`code`, message).
    #[error("{1}")]
    AiConflict(&'static str, &'static str),
    #[error("presentation not found")]
    PresentationNotFound,
    /// Speech input is off (no `STUDY_STT_PATH_SECRET`) or whisper-server does not answer (C1).
    #[error("speech-to-text is unavailable; type the talk instead")]
    SttUnavailable,
}

impl ApiError {
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            Self::CardNotFound(_)
            | Self::RouteNotFound
            | Self::MockSessionNotFound
            | Self::AiSessionNotFound
            | Self::PresentationNotFound => StatusCode::NOT_FOUND,
            Self::InvalidId | Self::InvalidQuery(_) | Self::InvalidBody(_) => {
                StatusCode::BAD_REQUEST
            }
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::Storage => StatusCode::INTERNAL_SERVER_ERROR,
            Self::GraderUnavailable
            | Self::AiUnavailable
            | Self::JudgeUnavailable
            | Self::SttUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::MockConflict(..) | Self::AiConflict(..) => StatusCode::CONFLICT,
            Self::AiBusy | Self::JudgeBusy => StatusCode::TOO_MANY_REQUESTS,
            Self::AiTimeout => StatusCode::GATEWAY_TIMEOUT,
            Self::AiBadOutput => StatusCode::BAD_GATEWAY,
        }
    }

    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::CardNotFound(_) => "CARD_NOT_FOUND",
            Self::InvalidId => "INVALID_ID",
            Self::InvalidQuery(_) => "INVALID_QUERY",
            Self::RouteNotFound => "NOT_FOUND",
            Self::MethodNotAllowed => "METHOD_NOT_ALLOWED",
            Self::InvalidBody(_) => "INVALID_BODY",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::PayloadTooLarge => "PAYLOAD_TOO_LARGE",
            Self::UnsupportedMediaType => "UNSUPPORTED_MEDIA_TYPE",
            Self::Storage => "STORAGE_ERROR",
            Self::GraderUnavailable => "GRADER_UNAVAILABLE",
            Self::MockSessionNotFound => "MOCK_SESSION_NOT_FOUND",
            Self::MockConflict(code, _) | Self::AiConflict(code, _) => code,
            Self::AiUnavailable => "AI_UNAVAILABLE",
            Self::AiBusy => "AI_BUSY",
            Self::AiTimeout => "AI_TIMEOUT",
            Self::AiBadOutput => "AI_BAD_OUTPUT",
            Self::AiSessionNotFound => "AI_SESSION_NOT_FOUND",
            Self::JudgeUnavailable => "JUDGE_UNAVAILABLE",
            Self::JudgeBusy => "JUDGE_BUSY",
            Self::PresentationNotFound => "AI_PRESENTATION_NOT_FOUND",
            Self::SttUnavailable => "STT_UNAVAILABLE",
        }
    }

    /// Logs the cause and returns the generic [`ApiError::Storage`].
    pub fn storage(cause: &dyn std::fmt::Display) -> Self {
        tracing::error!("review storage: {cause}");
        Self::Storage
    }
}

impl From<crate::review::DbError> for ApiError {
    fn from(e: crate::review::DbError) -> Self {
        Self::storage(&e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": { "code": self.code(), "message": self.to_string() } });
        let mut res = (self.status(), Json(body)).into_response();
        if matches!(self, Self::Unauthorized) {
            res.headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        res
    }
}
