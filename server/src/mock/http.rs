//! Mock interview routes (`docs/API.md` §6). Writes take the same `STUDY_API_TOKEN` gate as
//! review writes; DB work runs on the blocking pool.

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use super::ScoreBasis;
use crate::api::{AppState, is_valid_id};
use crate::content::model::CardType;
use crate::error::ApiError;
use crate::review::MockRefusal;
use crate::review::http::{authorize, blocking, iso};
use crate::review::{Rating, State as CardStateKind};

pub const DEFAULT_COUNT: usize = 5;
pub const MAX_COUNT: usize = 20;
const TIME_LIMIT: std::ops::RangeInclusive<i64> = 60..=14_400;
const ELAPSED: std::ops::RangeInclusive<i64> = 0..=86_400;

const SESSION_HELP: &str = "body must be JSON {\"domain\": <id>, \"count\"?: 1-20, \
\"timeLimitSec\"?: 60-14400} with no other fields";
const ANSWER_HELP: &str = "body must be JSON {\"cardId\": <id>, \"selfScore\": 1|2|3|4, \
\"elapsedSec\": 0-86400, \"aiSessionId\"?: <graded AI session of this card>} with no other fields";

fn body_error(rejection: &JsonRejection, help: &str) -> ApiError {
    match rejection {
        JsonRejection::MissingJsonContentType(_) => ApiError::UnsupportedMediaType,
        r if r.status() == StatusCode::PAYLOAD_TOO_LARGE => ApiError::PayloadTooLarge,
        // The rejection text quotes the input; never send it back.
        _ => ApiError::InvalidBody(help.into()),
    }
}

/// Session ids are positive integers; anything else is simply not found.
fn session_id(raw: &str) -> Result<i64, ApiError> {
    raw.parse::<i64>()
        .ok()
        .filter(|&n| n > 0 && raw.len() <= 19 && raw.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(ApiError::MockSessionNotFound)
}

fn refused(r: MockRefusal, card_id: &str) -> ApiError {
    match r {
        MockRefusal::CardGone => ApiError::CardNotFound(card_id.to_owned()),
        MockRefusal::NoSession => ApiError::MockSessionNotFound,
        MockRefusal::Finished => {
            ApiError::MockConflict("MOCK_SESSION_FINISHED", "this mock session is finished")
        }
        MockRefusal::NotInSession => {
            ApiError::InvalidBody("cardId is not a card of this session".into())
        }
        MockRefusal::AlreadyAnswered => ApiError::MockConflict(
            "MOCK_ALREADY_ANSWERED",
            "this card already has a score in this session",
        ),
        MockRefusal::NothingAnswered => ApiError::MockConflict(
            "MOCK_NOTHING_ANSWERED",
            "score at least one card before finishing the session",
        ),
        MockRefusal::AiSessionMismatch => ApiError::InvalidBody(
            "aiSessionId must be a graded AI session for this card (and this mock session)".into(),
        ),
    }
}

// ---------- POST /api/mock/sessions ----------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SessionBody {
    domain: String,
    count: Option<usize>,
    time_limit_sec: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionItem {
    question_id: String,
    #[serde(rename = "type")]
    card_type: CardType,
    topic_id: String,
    scope_ref: String,
    suggested_sec: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionView {
    session_id: i64,
    domain: String,
    started_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_limit_sec: Option<i64>,
    /// Cards the domain has; `items` may be fewer (count, per-topic cap).
    pool_size: usize,
    /// Questions only: the answer side comes from `GET /api/cards/{id}` once revealed.
    items: Vec<SessionItem>,
}

pub async fn create_session(
    State(app): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<SessionBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let Json(body) = body.map_err(|r| body_error(&r, SESSION_HELP))?;
    let store = app.store.clone();
    let Some(domain) = store
        .interview()
        .domains
        .iter()
        .find(|d| d.id == body.domain)
    else {
        let ids: Vec<&str> = store
            .interview()
            .domains
            .iter()
            .map(|d| d.id.as_str())
            .collect();
        return Err(ApiError::InvalidBody(format!(
            "domain must be one of: {}",
            ids.join(", ")
        )));
    };
    let domain = domain.id.clone();
    let count = body.count.unwrap_or(DEFAULT_COUNT);
    if !(1..=MAX_COUNT).contains(&count) {
        return Err(ApiError::InvalidBody(format!(
            "count must be between 1 and {MAX_COUNT}"
        )));
    }
    if body
        .time_limit_sec
        .is_some_and(|t| !TIME_LIMIT.contains(&t))
    {
        return Err(ApiError::InvalidBody(
            "timeLimitSec must be between 60 and 14400".into(),
        ));
    }
    let review = app.review.clone();
    let view = blocking(move || {
        let now = review.now();
        let seed = super::seed_from(now);
        let answers = review.db().mock_answers()?;
        // Question order follows the self-score on either basis: every answer has one, so a
        // card answered without the AI interviewer is not treated as unseen.
        let last = super::latest_by(&answers, ScoreBasis::SelfScore);
        let pool_size = super::pool(store.cards(), &domain).count();
        let picked = super::plan(super::pool(store.cards(), &domain), &last, seed, count);
        if picked.is_empty() {
            return Err(ApiError::MockConflict(
                "MOCK_POOL_EMPTY",
                "this domain has no interview cards yet",
            ));
        }
        let ids: Vec<&str> = picked.iter().map(|c| c.id.as_str()).collect();
        let id = review
            .db()
            .create_mock_session(&domain, seed, body.time_limit_sec, now, &ids)?;
        tracing::info!(session = id, %domain, items = ids.len(), "mock session started");
        Ok(SessionView {
            session_id: id,
            domain,
            started_at: iso(now),
            time_limit_sec: body.time_limit_sec,
            pool_size,
            items: picked
                .iter()
                .map(|c| SessionItem {
                    question_id: c.id.clone(),
                    card_type: c.card_type,
                    topic_id: c.topic_id.clone(),
                    scope_ref: c
                        .interview
                        .as_ref()
                        .and_then(|i| i.scope_refs.first().cloned())
                        .unwrap_or_default(),
                    suggested_sec: super::suggested_sec(c),
                })
                .collect(),
        })
    })
    .await?;
    Ok((StatusCode::CREATED, Json(view)).into_response())
}

// ---------- POST /api/mock/sessions/{id}/answers ----------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AnswerBody {
    card_id: String,
    self_score: i64,
    elapsed_sec: i64,
    /// A graded AI interviewer session for this card: its 1–4 score is stored with the answer.
    ai_session_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AnswerView {
    session_id: i64,
    question_id: String,
    self_score: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    ai_session_id: Option<i64>,
    elapsed_sec: i64,
    /// The FSRS state after the same number was recorded as a review rating.
    review_state: CardStateKind,
    next_due: String,
}

pub async fn answer(
    State(app): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    body: Result<Json<AnswerBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let session = session_id(&raw)?;
    let Json(body) = body.map_err(|r| body_error(&r, ANSWER_HELP))?;
    if !is_valid_id(&body.card_id) {
        return Err(ApiError::InvalidId);
    }
    // A card hidden or removed since the session started cannot be scored (checked in the DB
    // call, after session membership).
    let in_store = app.store.card(&body.card_id).is_some();
    let rating = Rating::from_number(body.self_score)
        .ok_or_else(|| ApiError::InvalidBody("selfScore must be 1, 2, 3 or 4".into()))?;
    if !ELAPSED.contains(&body.elapsed_sec) {
        return Err(ApiError::InvalidBody(
            "elapsedSec must be between 0 and 86400".into(),
        ));
    }
    let review = app.review.clone();
    let view = blocking(move || {
        let now = review.now();
        let scheduler = review.scheduler().clone();
        let next = review
            .db()
            .record_mock_answer_with_ai(
                session,
                &body.card_id,
                in_store,
                rating,
                body.elapsed_sec,
                body.ai_session_id,
                now,
                |prev| scheduler.review(prev, rating, now),
            )?
            .map_err(|r| refused(r, &body.card_id))?;
        tracing::info!(session, card = %body.card_id, score = rating.number(), "mock answer");
        Ok(AnswerView {
            session_id: session,
            question_id: body.card_id,
            self_score: rating.number(),
            ai_session_id: body.ai_session_id,
            elapsed_sec: body.elapsed_sec,
            review_state: next.state,
            next_due: iso(next.due),
        })
    })
    .await?;
    Ok(Json(view).into_response())
}

// ---------- POST /api/mock/sessions/{id}/finish ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FinishView {
    session_id: i64,
    domain: String,
    finished_at: String,
    total: usize,
    answered: usize,
    average_score: f64,
    total_elapsed_sec: i64,
}

pub async fn finish(
    State(app): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let session = session_id(&raw)?;
    let review = app.review.clone();
    let view = blocking(move || {
        let now = review.now();
        let (row, answers) = review
            .db()
            .finish_mock_session(session, now)?
            .map_err(|r| refused(r, ""))?;
        let sum: usize = answers.iter().map(|a| usize::from(a.self_score)).sum();
        #[allow(clippy::cast_precision_loss)]
        let average_score = sum as f64 / answers.len() as f64;
        tracing::info!(session, answered = answers.len(), "mock session finished");
        Ok(FinishView {
            session_id: session,
            domain: row.domain,
            finished_at: iso(now),
            total: row.card_ids.len(),
            answered: answers.len(),
            average_score,
            total_elapsed_sec: answers.iter().map(|a| a.elapsed_sec).sum(),
        })
    })
    .await?;
    Ok(Json(view).into_response())
}

// ---------- GET /api/mock/readiness ----------

pub async fn readiness(State(app): State<AppState>) -> Result<Response, ApiError> {
    let (store, review, basis) = (app.store.clone(), app.review.clone(), app.score_basis);
    let r = blocking(move || {
        let now = review.now();
        let (answers, finished) = {
            let db = review.db();
            (
                db.mock_answers()?,
                db.finished_mock_sessions(basis == ScoreBasis::Ai)?,
            )
        };
        Ok(super::readiness_by(
            store.interview(),
            store.cards(),
            &answers,
            &finished,
            now,
            basis,
        ))
    })
    .await?;
    Ok(Json(r).into_response())
}
