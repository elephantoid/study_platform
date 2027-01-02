//! Local model access (`docs/AI_INTERVIEWER.md`). Every call goes to a URL that
//! [`crate::config`] has already pinned to this machine; nothing here takes a URL from a request.
//!
//! - [`Llm`]: Ollama `/api/chat` with a JSON-schema `format` and explicit `think`.
//! - Resource limits (§2.3): one model call at a time plus one waiting ([`AiError::Busy`]
//!   beyond that), a timeout per call kind ([`AiError::Timeout`]), an output-token cap.
//! - Model check (§4.1 layer 2): the model must be listed by `GET /api/tags`, must not be a
//!   cloud model (name or `remote_host`), and its digest is kept for result caching.

pub mod http;
pub mod interviewer;
pub mod judge;
pub mod ollama;
pub mod present;
pub mod presentation;
pub mod session;
pub mod stt;

pub use ollama::{CallKind, ChatMessage, Llm, ModelInfo, Role};

/// Why a model call produced no result. Maps to `ApiError::Ai*` (docs/API.md §4.8).
#[derive(Debug, thiserror::Error)]
pub enum AiError {
    /// The model server is down, the model is not pulled, or it is a cloud model.
    #[error("local model unavailable: {0}")]
    Unavailable(String),
    /// One call is running and one is waiting.
    #[error("local model busy")]
    Busy,
    #[error("local model call timed out")]
    Timeout,
    /// The answer was not JSON or did not match the schema.
    #[error("local model output rejected: {0}")]
    BadOutput(String),
    /// The answer hit `num_predict` before it closed, or came back empty. Temperature 0 and a
    /// fixed seed give the same answer for the same input, so callers do not retry it.
    #[error("local model output rejected: cut off at num_predict or empty")]
    CutOff,
    /// The service refused the input itself (whisper-server could not decode the recording).
    #[error("input rejected: {0}")]
    Rejected(String),
}
