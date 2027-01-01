//! Presentation routes (`docs/API.md` §8.4, C1). A talk is recorded (or typed), transcribed
//! by the host's whisper-server with segment timestamps, timed by code, and evaluated once by
//! the local model. Audio is never stored or logged; the transcript is.

use axum::Json;
use axum::body::Body;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use super::presentation::{
    self, Evaluation, Judgment, MAX_TEXT_CHARS, MAX_TOPIC_CHARS, Source, TARGET_MINUTES, Timing,
};
use super::session::{body_error, call, card, gradable, has_control, llm, session_id};
use super::stt::{self, MAX_AUDIO_BYTES, MAX_AUDIO_SECONDS, Segment, Transcript};
use super::{AiError, CallKind};
use crate::api::{AppState, is_valid_id};
use crate::content::model::Card;
use crate::error::ApiError;
use crate::review::http::{authorize, blocking, iso};
use crate::review::present_db::{NewPresentation, PresentationRow};

/// Route body limit for a recording.
pub const AUDIO_BODY_BYTES: usize = MAX_AUDIO_BYTES;
/// Route body limit for a typed talk: 12 000 characters even when every one is a JSON
/// `\uXXXX\uXXXX` surrogate pair (12 bytes), plus the other fields.
pub const TEXT_BODY_BYTES: usize = 160 * 1024;
/// `ai_presentation.transcript` CHECK (migration 6), in characters.
const MAX_TRANSCRIPT_JSON_CHARS: usize = 262_144;

const TEXT_HELP: &str = "body must be JSON {\"cardId\": <id> | \"topic\": <1–200 characters>, \
     \"targetMinutes\": 3 | 5 | 10, \"text\": <1–12000 characters>} with no other fields";
const AUDIO_HELP: &str = "query must be ?cardId=<id> or ?topic=<1–200 characters>, and \
     &targetMinutes=3|5|10; the body is the recording (audio/webm, audio/mp4, audio/ogg or audio/wav)";

/// What the talk is about: a card (facts from the card) or a free topic (no fact checking).
enum Subject {
    Card(Box<Card>),
    Topic(String),
}

fn subject(
    app: &AppState,
    card_id: Option<String>,
    topic: Option<String>,
    help: &str,
) -> Result<Subject, ApiError> {
    match (card_id, topic) {
        (Some(id), None) => {
            if !is_valid_id(&id) {
                return Err(ApiError::InvalidId);
            }
            let c = card(app, &id)?;
            if !gradable(&c) {
                return Err(ApiError::InvalidBody(
                    "a card talk needs an open card with a 10-point rubric".into(),
                ));
            }
            Ok(Subject::Card(Box::new(c)))
        }
        (None, Some(t)) => {
            let t = t.trim().to_owned();
            // One line, and no U+FFFD: the query parser decodes invalid UTF-8 lossily.
            if t.is_empty()
                || t.chars().count() > MAX_TOPIC_CHARS
                || t.chars().any(|c| c.is_control() || c == '\u{FFFD}')
            {
                return Err(ApiError::InvalidBody(help.into()));
            }
            Ok(Subject::Topic(t))
        }
        _ => Err(ApiError::InvalidBody(help.into())),
    }
}

fn target(minutes: u32, help: &str) -> Result<u32, ApiError> {
    TARGET_MINUTES
        .contains(&minutes)
        .then_some(minutes)
        .ok_or_else(|| ApiError::InvalidBody(help.into()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct View {
    presentation_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    card_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    topic: Option<String>,
    source: Source,
    transcript: String,
    /// Whisper segments (audio only).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    segments: Vec<Segment>,
    timing: Timing,
    model: String,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    evaluation: Option<Evaluation>,
}

fn corrupt(what: &str) -> ApiError {
    ApiError::storage(&format!("ai_presentation: unreadable {what}"))
}

fn view(row: &PresentationRow) -> Result<View, ApiError> {
    let t: Transcript = serde_json::from_str(&row.transcript).map_err(|_| corrupt("transcript"))?;
    let timing: Timing = serde_json::from_str(&row.timing).map_err(|_| corrupt("timing"))?;
    let evaluation = row
        .result
        .as_deref()
        .map(serde_json::from_str::<Evaluation>)
        .transpose()
        .map_err(|_| corrupt("result"))?;
    let audio = timing.source == Source::Audio;
    Ok(View {
        presentation_id: row.id,
        card_id: row.card_id.clone(),
        topic: row.topic.clone(),
        source: timing.source,
        transcript: t.text(),
        segments: if audio { t.segments } else { Vec::new() },
        timing,
        model: row.model.clone(),
        created_at: iso(row.created_at),
        evaluation,
    })
}

async fn store(
    app: &AppState,
    subject: &Subject,
    transcript: &Transcript,
    timing: &Timing,
    model: String,
) -> Result<Response, ApiError> {
    let (card_id, topic) = match subject {
        Subject::Card(c) => (Some(c.id.clone()), None),
        Subject::Topic(t) => (None, Some(t.clone())),
    };
    let transcript = serde_json::to_string(transcript).map_err(|e| ApiError::storage(&e))?;
    if transcript.chars().count() > MAX_TRANSCRIPT_JSON_CHARS {
        // Only whisper output can be this long (a typed talk is at most 12 000 characters).
        tracing::warn!(
            chars = transcript.chars().count(),
            "stt: transcript too long to store"
        );
        return Err(ApiError::AiBadOutput);
    }
    let timing_json = serde_json::to_string(timing).map_err(|e| ApiError::storage(&e))?;
    let source = match timing.source {
        Source::Audio => "audio",
        Source::Text => "text",
    };
    let (review, now) = (app.review.clone(), app.review.now());
    let row = blocking(move || {
        let mut db = review.db();
        let id = db.create_presentation(
            &NewPresentation {
                card_id: card_id.as_deref(),
                topic: topic.as_deref(),
                source,
                transcript: &transcript,
                timing: &timing_json,
                model: &model,
            },
            now,
        )?;
        db.presentation(id)?.ok_or(ApiError::PresentationNotFound)
    })
    .await?;
    tracing::info!(presentation = row.id, source, "ai presentation stored");
    Ok((StatusCode::CREATED, Json(view(&row)?)).into_response())
}

// ---------- POST /api/ai/presentations (typed talk) ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TextBody {
    card_id: Option<String>,
    topic: Option<String>,
    target_minutes: u32,
    text: String,
}

pub async fn create_text(
    State(app): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<TextBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    let Json(body) = body.map_err(|r| body_error(&r, TEXT_HELP))?;
    let subject = subject(&app, body.card_id, body.topic, TEXT_HELP)?;
    let minutes = target(body.target_minutes, TEXT_HELP)?;
    let text = body.text.trim().to_owned();
    if text.is_empty() || text.chars().count() > MAX_TEXT_CHARS || has_control(&text) {
        return Err(ApiError::InvalidBody(TEXT_HELP.into()));
    }
    let timing = presentation::text_timing(&text, minutes);
    let transcript = Transcript {
        duration: timing.seconds.max(0.1),
        segments: vec![Segment {
            start: 0.0,
            end: timing.seconds.max(0.1),
            text,
        }],
    };
    store(
        &app,
        &subject,
        &transcript,
        &timing,
        llm.model_name().to_owned(),
    )
    .await
}

// ---------- POST /api/ai/presentations/audio (recording) ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AudioQuery {
    card_id: Option<String>,
    topic: Option<String>,
    target_minutes: u32,
}

pub async fn create_audio(
    State(app): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<AudioQuery>, QueryRejection>,
    body: Body,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    if !llm.stt_enabled() {
        return Err(ApiError::SttUnavailable);
    }
    let Query(q) = query.map_err(|_| ApiError::InvalidQuery(AUDIO_HELP.into()))?;
    let subject = subject(&app, q.card_id, q.topic, AUDIO_HELP)?;
    let minutes = target(q.target_minutes, AUDIO_HELP)?;
    // The body is read only now: after the token and the checks above, one upload at a time.
    let _upload = llm.upload.try_acquire().map_err(|_| ApiError::AiBusy)?;
    let audio = axum::body::to_bytes(body, MAX_AUDIO_BYTES)
        .await
        .map_err(|e| {
            let too_large = std::error::Error::source(&e)
                .is_some_and(<dyn std::error::Error>::is::<http_body_util::LengthLimitError>);
            if too_large {
                ApiError::PayloadTooLarge
            } else {
                ApiError::InvalidBody(AUDIO_HELP.into())
            }
        })?;
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let Some(kind) = stt::audio_kind(&audio, content_type) else {
        return Err(ApiError::InvalidBody(
            "the recording must be audio/webm, audio/mp4, audio/ogg or audio/wav, as declared"
                .into(),
        ));
    };
    let size = audio.len();
    let transcript = llm.transcribe(&audio, kind).await.map_err(|e| match e {
        AiError::Unavailable(cause) => {
            tracing::warn!("stt: {cause}");
            ApiError::SttUnavailable
        }
        AiError::Rejected(_) => ApiError::InvalidBody(
            "the recording could not be decoded (cut off or not audio); record again".into(),
        ),
        other => other.into(),
    })?;
    drop(audio);
    tracing::info!(
        kind,
        bytes = size,
        seconds = transcript.duration,
        "ai talk transcribed"
    );
    if transcript.duration > MAX_AUDIO_SECONDS {
        return Err(ApiError::InvalidBody(
            "the talk is longer than 10 min 30 s".into(),
        ));
    }
    if transcript.segments.is_empty() {
        return Err(ApiError::InvalidBody(
            "no speech was recognized in the recording".into(),
        ));
    }
    let timing = presentation::audio_timing(&transcript, minutes);
    store(
        &app,
        &subject,
        &transcript,
        &timing,
        llm.model_name().to_owned(),
    )
    .await
}

// ---------- /api/ai/presentations/{id} ----------

fn load(app: &AppState, id: i64) -> impl Future<Output = Result<PresentationRow, ApiError>> {
    let review = app.review.clone();
    blocking(move || {
        review
            .db()
            .presentation(id)?
            .ok_or(ApiError::PresentationNotFound)
    })
}

fn presentation_id(raw: &str) -> Result<i64, ApiError> {
    session_id(raw).map_err(|_| ApiError::PresentationNotFound)
}

pub async fn get_presentation(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(raw): Path<String>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let row = load(&app, presentation_id(&raw)?).await?;
    Ok(Json(view(&row)?).into_response())
}

pub async fn delete_presentation(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(raw): Path<String>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let id = presentation_id(&raw)?;
    let review = app.review.clone();
    let gone = blocking(move || Ok(review.db().delete_presentation(id)?)).await?;
    if gone {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(ApiError::PresentationNotFound)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EvaluatedView {
    presentation_id: i64,
    /// The stored evaluation was returned (this or a concurrent call made it earlier).
    cached: bool,
    #[serde(flatten)]
    evaluation: Evaluation,
}

/// `POST /api/ai/presentations/{id}/evaluate`: one model call, stored; later calls return it.
pub async fn evaluate(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(raw): Path<String>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    let id = presentation_id(&raw)?;
    let _one = llm.evaluating.lock().await;
    let row = load(&app, id).await?;
    let stored =
        |json: &str| serde_json::from_str::<Evaluation>(json).map_err(|_| corrupt("result"));
    if let Some(json) = &row.result {
        return Ok(Json(EvaluatedView {
            presentation_id: id,
            cached: true,
            evaluation: stored(json)?,
        })
        .into_response());
    }
    let transcript: Transcript =
        serde_json::from_str(&row.transcript).map_err(|_| corrupt("transcript"))?;
    let timing: Timing = serde_json::from_str(&row.timing).map_err(|_| corrupt("timing"))?;
    let card = row.card_id.as_deref().map(|c| card(&app, c)).transpose()?;
    let talk = transcript.text();
    let (j, _) = call::<Judgment>(
        &llm,
        CallKind::Grade,
        &presentation::messages(card.as_ref(), row.topic.as_deref(), &talk, &timing),
        &presentation::schema(),
    )
    .await?;
    let evaluation = presentation::evaluate(card.as_ref(), &talk, timing, &j);
    let json = serde_json::to_string(&evaluation).map_err(|e| ApiError::storage(&e))?;
    let (review, now) = (app.review.clone(), app.review.now());
    let saved = blocking(move || Ok(review.db().save_presentation_result(id, &json, now)?))
        .await?
        .ok_or(ApiError::PresentationNotFound)?;
    // Under `evaluating` nobody else saved in between, so this is the evaluation just made.
    tracing::info!(presentation = id, "ai presentation evaluated");
    Ok(Json(EvaluatedView {
        presentation_id: id,
        cached: false,
        evaluation: stored(&saved)?,
    })
    .into_response())
}
