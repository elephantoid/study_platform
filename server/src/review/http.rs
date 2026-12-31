//! Review routes (`docs/API.md` §4). DB work runs on the blocking pool.

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use super::{Day, LogRow, Rating, Review, State as CardStateKind, is_due, is_later_today};
use crate::api::{AppState, TypeFilter, checked_id, checked_standards, in_standards, is_valid_id};
use crate::config::MAX_NEW_CARDS_PER_DAY;
use crate::content::Store;
use crate::content::model::{Card, CardType, RoleId, Status};
use crate::error::ApiError;

pub const DEFAULT_QUEUE_LIMIT: usize = 20;
pub const MAX_QUEUE_LIMIT: usize = 200;
/// Request bodies above this are rejected with 413 (a rating body is ~15 bytes).
pub const MAX_BODY_BYTES: usize = 1024;
const LOG_LIMIT: u32 = 50;

const QUEUE_HELP: &str = "invalid query. Allowed: limit=1-200, newLimit=0-1000, \
type=concept|quiz|open|mcq, topic=<id>, role=mle|rs|agent|ds|eip, \
standard=<examStandard>[,<examStandard>…]";
const BODY_HELP: &str = "body must be JSON {\"rating\": 1|2|3|4} with no other fields";

pub(crate) fn iso(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Runs DB work off the async runtime.
pub(crate) async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ApiError::storage(&e))?
}

/// Constant-time equality (length is not secret).
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// `STUDY_API_TOKEN` gate for writes. No token configured = open (docs/API.md §4.5).
pub(crate) fn authorize(review: &Review, headers: &HeaderMap) -> Result<(), ApiError> {
    let Some(token) = &review.api_token else {
        return Ok(());
    };
    let given = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim);
    match given {
        Some(g) if ct_eq(g.as_bytes(), token.as_bytes()) => Ok(()),
        _ => Err(ApiError::Unauthorized),
    }
}

pub(crate) fn existing_card<'a>(store: &'a Store, id: &str) -> Result<&'a Card, ApiError> {
    if !is_valid_id(id) {
        return Err(ApiError::InvalidId);
    }
    store
        .card(id)
        .ok_or_else(|| ApiError::CardNotFound(id.to_owned()))
}

/// Today's review logs, limited to cards still in `content/`.
fn logs_today(store: &Store, logs: Vec<LogRow>) -> Vec<LogRow> {
    logs.into_iter()
        .filter(|l| store.card(&l.card_id).is_some())
        .collect()
}

// ---------- GET /api/review/queue ----------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct QueueQuery {
    limit: Option<usize>,
    new_limit: Option<u32>,
    #[serde(rename = "type")]
    card_type: Option<TypeFilter>,
    topic: Option<String>,
    role: Option<RoleId>,
    standard: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QueueItem {
    question_id: String,
    #[serde(rename = "type")]
    card_type: CardType,
    topic_id: String,
    status: Status,
    state: CardStateKind,
    due: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QueueResponse {
    items: Vec<QueueItem>,
    due_count: usize,
    new_count: usize,
    later_today: usize,
    new_limit: u32,
    day: String,
}

pub async fn queue(
    State(app): State<AppState>,
    query: Result<Query<QueueQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let Query(q) = query.map_err(|_| ApiError::InvalidQuery(QUEUE_HELP.into()))?;
    let store = app.store.clone();
    let topic = checked_id("topic", q.topic.as_deref(), |v| store.has_topic(v))?.map(str::to_owned);
    let standards = checked_standards(q.standard.as_deref(), &store)?;
    let role = q.role;
    let limit = q.limit.unwrap_or(DEFAULT_QUEUE_LIMIT);
    if !(1..=MAX_QUEUE_LIMIT).contains(&limit) {
        return Err(ApiError::InvalidQuery(format!(
            "limit must be between 1 and {MAX_QUEUE_LIMIT}"
        )));
    }
    let new_limit = q.new_limit.unwrap_or(app.review.new_cards_per_day);
    if new_limit > MAX_NEW_CARDS_PER_DAY {
        return Err(ApiError::InvalidQuery(format!(
            "newLimit must be between 0 and {MAX_NEW_CARDS_PER_DAY}"
        )));
    }
    let review = app.review.clone();
    let body = blocking(move || {
        let now = review.now();
        let day = review.day(now);
        let (states, logs) = {
            let db = review.db();
            (db.all_states()?, db.logs_since(day.start)?)
        };
        let introduced = super::new_introduced(&logs_today(&store, logs));
        let new_left = usize::try_from(new_limit)
            .unwrap_or(usize::MAX)
            .saturating_sub(introduced);
        let cards = store
            .cards()
            .iter()
            .filter(|c| q.card_type.is_none_or(|t| t.matches(c.card_type)))
            .filter(|c| {
                topic
                    .as_deref()
                    .is_none_or(|t| c.topic_path.iter().any(|p| p == t))
            })
            .filter(|c| role.is_none_or(|r| c.roles.contains(&r)))
            .filter(|c| in_standards(c, standards.as_deref()));
        let cards = by_role_weight(cards, &store, role);
        let plan = super::plan_queue(cards.into_iter(), &states, now, &day, new_left);
        Ok(QueueResponse {
            items: plan
                .entries
                .iter()
                .take(limit)
                .map(|e| QueueItem {
                    question_id: e.card.id.clone(),
                    card_type: e.card.card_type,
                    topic_id: e.card.topic_id.clone(),
                    status: e.card.status,
                    state: e.state,
                    due: e.due.map(iso),
                })
                .collect(),
            due_count: plan.due_count,
            new_count: plan.new_count,
            later_today: plan.later_today,
            new_limit,
            day: day.date.to_string(),
        })
    })
    .await?;
    Ok(Json(body).into_response())
}

/// With a role, orders cards by that role's weight on the card's topic (`topics.yaml`, 3 first,
/// a topic without the role last), keeping id order within a weight. The plan keeps this order
/// for new cards, so a role queue starts with its core topics instead of whatever sorts first by
/// id (`docs/API.md` §4). Without a role the id order is unchanged.
fn by_role_weight<'a>(
    cards: impl Iterator<Item = &'a Card>,
    store: &Store,
    role: Option<RoleId>,
) -> Vec<&'a Card> {
    let mut cards: Vec<&Card> = cards.collect();
    if let Some(role) = role {
        let weight: std::collections::HashMap<&str, u8> = store
            .topics()
            .iter()
            .map(|t| (t.id.as_str(), t.roles.get(&role).copied().unwrap_or(0)))
            .collect();
        // Stable: equal weights stay in id order.
        cards.sort_by_key(|c| {
            std::cmp::Reverse(weight.get(c.topic_id.as_str()).copied().unwrap_or(0))
        });
    }
    cards
}

// ---------- POST /api/review/{id} ----------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RateBody {
    rating: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RateResponse {
    question_id: String,
    rating: u8,
    state: CardStateKind,
    next_due: String,
    scheduled_days: i64,
    stability: f64,
    difficulty: f64,
    reps: i64,
    lapses: i64,
    last_review: String,
}

fn body_error(rejection: &JsonRejection) -> ApiError {
    match rejection {
        JsonRejection::MissingJsonContentType(_) => ApiError::UnsupportedMediaType,
        r if r.status() == StatusCode::PAYLOAD_TOO_LARGE => ApiError::PayloadTooLarge,
        // The rejection text quotes the input; never send it back.
        _ => ApiError::InvalidBody(BODY_HELP.into()),
    }
}

pub async fn rate(
    State(app): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    body: Result<Json<RateBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    // Auth before anything that reveals whether the card or body is valid.
    authorize(&app.review, &headers)?;
    existing_card(&app.store, &id)?;
    let Json(body) = body.map_err(|r| body_error(&r))?;
    let rating = Rating::from_number(body.rating)
        .ok_or_else(|| ApiError::InvalidBody("rating must be 1, 2, 3 or 4".into()))?;
    let review = app.review.clone();
    let res = blocking(move || {
        let now = review.now();
        let scheduler = review.scheduler().clone();
        let next = review
            .db()
            .record_review(&id, rating, now, |prev| scheduler.review(prev, rating, now))?;
        tracing::info!(card = %id, rating = rating.number(), state = ?next.state, "reviewed");
        Ok(RateResponse {
            question_id: id,
            rating: rating.number(),
            state: next.state,
            next_due: iso(next.due),
            scheduled_days: next.scheduled_days,
            stability: next.stability,
            difficulty: next.difficulty,
            reps: next.reps,
            lapses: next.lapses,
            last_review: iso(next.last_review),
        })
    })
    .await?;
    Ok(Json(res).into_response())
}

// ---------- GET /api/review/{id} ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LogView {
    rating: u8,
    state_before: CardStateKind,
    state_after: CardStateKind,
    reviewed_at: String,
    scheduled_days: i64,
    due: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CardStateView {
    question_id: String,
    #[serde(rename = "type")]
    card_type: CardType,
    topic_id: String,
    status: Status,
    state: CardStateKind,
    due: Option<String>,
    stability: Option<f64>,
    difficulty: Option<f64>,
    scheduled_days: i64,
    reps: i64,
    lapses: i64,
    last_review: Option<String>,
    logs: Vec<LogView>,
}

pub async fn card_state(
    State(app): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let card = existing_card(&app.store, &id)?;
    let (card_type, topic_id, status) = (card.card_type, card.topic_id.clone(), card.status);
    let review = app.review.clone();
    let view = blocking(move || {
        let (st, logs) = {
            let db = review.db();
            (db.card_state(&id)?, db.logs_for(&id, LOG_LIMIT)?)
        };
        Ok(CardStateView {
            question_id: id,
            card_type,
            topic_id,
            status,
            state: st.as_ref().map_or(CardStateKind::New, |s| s.state),
            due: st.as_ref().map(|s| iso(s.due)),
            stability: st.as_ref().map(|s| s.stability),
            difficulty: st.as_ref().map(|s| s.difficulty),
            scheduled_days: st.as_ref().map_or(0, |s| s.scheduled_days),
            reps: st.as_ref().map_or(0, |s| s.reps),
            lapses: st.as_ref().map_or(0, |s| s.lapses),
            last_review: st.as_ref().map(|s| iso(s.last_review)),
            logs: logs
                .into_iter()
                .map(|l| LogView {
                    rating: l.rating,
                    state_before: l.state_before,
                    state_after: l.state_after,
                    reviewed_at: iso(l.reviewed_at),
                    scheduled_days: l.scheduled_days,
                    due: iso(l.due),
                })
                .collect(),
        })
    })
    .await?;
    Ok(Json(view).into_response())
}

// ---------- GET /api/review/stats ----------

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct TypeStats {
    reviewed_today: usize,
    due_now: usize,
}

#[derive(Serialize)]
struct ByType {
    concept: TypeStats,
    quiz: TypeStats,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Stats {
    day: String,
    utc_offset: String,
    reviewed_today: usize,
    again_today: usize,
    new_today: usize,
    due_now: usize,
    later_today: usize,
    new_available: usize,
    new_limit: u32,
    by_type: ByType,
    tracked: usize,
    total_reviews: i64,
}

fn compute_stats(
    store: &Store,
    review: &Review,
    now: DateTime<Utc>,
    day: &Day,
) -> Result<Stats, ApiError> {
    let (states, logs, counts) = {
        let db = review.db();
        (
            db.all_states()?,
            db.logs_since(day.start)?,
            db.review_counts()?,
        )
    };
    let logs = logs_today(store, logs);
    let mut by_type = ByType {
        concept: TypeStats::default(),
        quiz: TypeStats::default(),
    };
    for l in &logs {
        if let Some(c) = store.card(&l.card_id) {
            if c.card_type.is_quiz() {
                by_type.quiz.reviewed_today += 1;
            } else {
                by_type.concept.reviewed_today += 1;
            }
        }
    }
    let (mut due_now, mut later_today, mut tracked) = (0, 0, 0);
    for (id, &(state, due)) in &states {
        let Some(c) = store.card(id) else { continue };
        tracked += 1;
        if is_due(state, due, now, day) {
            due_now += 1;
            if c.card_type.is_quiz() {
                by_type.quiz.due_now += 1;
            } else {
                by_type.concept.due_now += 1;
            }
        } else if is_later_today(state, due, now, day) {
            later_today += 1;
        }
    }
    let new_today = super::new_introduced(&logs);
    let unseen = store.cards().len() - tracked;
    let new_limit = review.new_cards_per_day;
    let new_left = usize::try_from(new_limit)
        .unwrap_or(usize::MAX)
        .saturating_sub(new_today);
    let total_reviews = counts
        .iter()
        .filter(|(id, _)| store.card(id).is_some())
        .map(|(_, n)| n)
        .sum();
    Ok(Stats {
        day: day.date.to_string(),
        utc_offset: review.utc_offset.to_string(),
        reviewed_today: logs.len(),
        again_today: logs.iter().filter(|l| l.rating == 1).count(),
        new_today,
        due_now,
        later_today,
        new_available: new_left.min(unseen),
        new_limit,
        by_type,
        tracked,
        total_reviews,
    })
}

/// Always over every card: unlike the queue, stats take no `role`/`standard` filter.
pub async fn stats(State(app): State<AppState>) -> Result<Response, ApiError> {
    let (store, review) = (app.store.clone(), app.review.clone());
    let s = blocking(move || {
        let now = review.now();
        let day = review.day(now);
        compute_stats(&store, &review, now, &day)
    })
    .await?;
    Ok(Json(s).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_eq() {
        assert!(ct_eq(b"abc", b"abc"));
        assert!(!ct_eq(b"abc", b"abd"));
        assert!(!ct_eq(b"abc", b"abcd"));
    }
}
