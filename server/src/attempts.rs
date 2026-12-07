//! `POST /api/attempts` (docs/API.md §5). Only `mcq` is graded here, deterministically:
//! the chosen index against `answerIndex`. The answer and the `## 해설` leave the server
//! only in this response, never with the card (CONTRACT §3.2), so a learner sees them
//! after committing to an answer. Guarded by `STUDY_API_TOKEN` like the review POST.
//! Nothing is stored; the FSRS rating stays a separate
//! `POST /api/review/{id}` (the UI pins it to Again after a wrong answer).

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::{AppState, is_valid_id};
use crate::content::model::{Card, CardType};
use crate::error::ApiError;

const BODY_HELP: &str =
    "body must be JSON {\"questionId\": \"<id>\", \"answer\": <choice index>} with no other fields";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AttemptBody {
    question_id: String,
    answer: Value,
}

/// CONTRACT §4 `GradeResult` for an mcq, plus the fields an mcq needs to explain itself.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McqResult<'a> {
    question_id: &'a str,
    score: u8,
    max_score: u8,
    verdict: &'static str,
    criteria: [(); 0],
    deductions: [(); 0],
    feedback_ko: String,
    correct: bool,
    chosen_index: usize,
    correct_index: usize,
    explanation_md: &'a str,
    /// FSRS rating the UI should use: Again (1) after a wrong answer, otherwise Good (3)
    /// as the default the learner may lower to Hard or raise to Easy.
    suggested_rating: u8,
}

fn body_error(rejection: &JsonRejection) -> ApiError {
    match rejection {
        JsonRejection::MissingJsonContentType(_) => ApiError::UnsupportedMediaType,
        r if r.status() == StatusCode::PAYLOAD_TOO_LARGE => ApiError::PayloadTooLarge,
        // The rejection text quotes the input; never send it back.
        _ => ApiError::InvalidBody(BODY_HELP.into()),
    }
}

/// Grades one mcq answer. `answer` must be a choice index (an integer, not a string).
///
/// # Errors
/// `InvalidBody` for a bad index or a concept card, `GraderUnavailable` for open cards.
pub fn grade_mcq<'a>(card: &'a Card, answer: &Value) -> Result<McqResult<'a>, ApiError> {
    match card.card_type {
        CardType::Mcq => {}
        CardType::Concept => {
            return Err(ApiError::InvalidBody(
                "concept cards are not graded; rate them with POST /api/review/{id}".into(),
            ));
        }
        CardType::Open => return Err(ApiError::GraderUnavailable),
    }
    // The loader guarantees these for every mcq (schema + answerIndex < choices.len()).
    let (Some(choices), Some(correct_index), Some(explanation_md)) = (
        card.choices.as_deref(),
        card.answer_index,
        card.explanation_md.as_deref(),
    ) else {
        return Err(ApiError::GraderUnavailable);
    };
    let chosen_index = answer
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&n| n < choices.len())
        .ok_or_else(|| {
            ApiError::InvalidBody(format!(
                "answer must be a choice index from 0 to {}",
                choices.len() - 1
            ))
        })?;
    let correct = chosen_index == correct_index;
    Ok(McqResult {
        question_id: &card.id,
        score: u8::from(correct),
        max_score: 1,
        verdict: if correct { "pass" } else { "fail" },
        criteria: [],
        deductions: [],
        feedback_ko: if correct {
            "정답입니다.".to_owned()
        } else {
            format!("오답입니다. 정답은 {}번입니다.", correct_index + 1)
        },
        correct,
        chosen_index,
        correct_index,
        explanation_md,
        suggested_rating: if correct { 3 } else { 1 },
    })
}

pub async fn attempt(
    State(app): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<AttemptBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    // Same STUDY_API_TOKEN gate as every other POST. The answer key is in the public
    // content repo, so this is parity for exposed deployments, not secrecy.
    crate::review::http::authorize(&app.review, &headers)?;
    let Json(body) = body.map_err(|r| body_error(&r))?;
    if !is_valid_id(&body.question_id) {
        return Err(ApiError::InvalidId);
    }
    let card = app
        .store
        .card(&body.question_id)
        .ok_or_else(|| ApiError::CardNotFound(body.question_id.clone()))?;
    Ok(Json(grade_mcq(card, &body.answer)?).into_response())
}
