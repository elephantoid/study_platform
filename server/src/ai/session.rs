//! AI interviewer routes (`docs/API.md` §8.3). Each answer runs one turn call; the code
//! picks the next question (`interviewer::select_next`). Grading runs one grade call and the
//! score is summed by `grader.rs`. Nothing is stored when a model call fails: the client can
//! send the same answer again.

use std::fmt::Write as _;
use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::interviewer::{
    self, Code, Context, GradeJudgment, Line, MAX_DRAWING_CHARS, MAX_FOLLOW_UPS, MIN_FOLLOW_UPS,
    ReadJudgment, Score, Target, TurnJudgment,
};
use super::judge::{self, JudgeResult};
use super::ollama::ChatOutput;
use super::{AiError, CallKind, ChatMessage, Llm};
use crate::api::{AppState, is_valid_id};
use crate::content::model::{Card, CardType};
use crate::error::ApiError;
use crate::grader::SCALE;
use crate::review::ai_db::{AiRefusal, AiSessionRow, NextQuestion};
use crate::review::http::{authorize, blocking, iso};

/// Largest answer, in bytes (§2.3).
pub const MAX_ANSWER_BYTES: usize = 8 * 1024;
/// Route body limit for answers: the text plus JSON quoting.
pub const ANSWER_BODY_BYTES: usize = 16 * 1024;
/// Route body limit for session creation and `/api/ai/judge`: a drawing reading or code
/// (8 KiB, JSON escaping can double it) plus the ids.
pub const CREATE_BODY_BYTES: usize = 32 * 1024;
/// Largest whiteboard image, decoded. The browser shrinks photos well below this.
pub const MAX_IMAGE_BYTES: usize = 1536 * 1024;
/// Route body limit for `/api/ai/read`: base64 of the largest image plus the card id.
pub const READ_BODY_BYTES: usize = MAX_IMAGE_BYTES * 4 / 3 + 4096;

const CREATE_HELP: &str = "body must be JSON {\"cardId\": <id>, \"mockSessionId\"?: <id>, \
     \"drawing\"?: <1–4000 characters> | \"coding\"?: {\"problem\": <slug>, \"code\": <1–8192 bytes>}} \
     with no other fields";
const JUDGE_HELP: &str = "body must be JSON {\"cardId\": <id>, \"problem\": <slug>, \
     \"code\": <1–8192 bytes, no control characters other than newline and tab>} with no other fields";
const READ_HELP: &str =
    "body must be JSON {\"cardId\": <id>, \"image\": <base64 JPEG or PNG>} with no other fields";

/// Candidate text: no control characters other than newline, tab and CR (they would break
/// the answer separator and `SQLite`'s length check).
pub(crate) fn has_control(text: &str) -> bool {
    text.chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
}
const ANSWER_HELP: &str = "body must be JSON {\"text\": <1–8192 bytes, no control characters \
     other than newline and tab>, \"expectedTurns\"?: <turns the client has seen>} with no other fields";

pub(crate) fn body_error(rejection: &JsonRejection, help: &str) -> ApiError {
    match rejection {
        JsonRejection::MissingJsonContentType(_) => ApiError::UnsupportedMediaType,
        r if r.status() == StatusCode::PAYLOAD_TOO_LARGE => ApiError::PayloadTooLarge,
        _ => ApiError::InvalidBody(help.into()),
    }
}

pub(crate) fn llm(app: &AppState) -> Result<Arc<Llm>, ApiError> {
    app.ai.clone().ok_or(ApiError::RouteNotFound)
}

pub(crate) fn session_id(raw: &str) -> Result<i64, ApiError> {
    raw.parse::<i64>()
        .ok()
        .filter(|&n| n > 0 && raw.len() <= 19 && raw.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(ApiError::AiSessionNotFound)
}

fn refused(r: AiRefusal) -> ApiError {
    match r {
        AiRefusal::NoSession => ApiError::AiSessionNotFound,
        AiRefusal::MockMismatch => ApiError::InvalidBody(
            "mockSessionId must be an open mock session that contains this card".into(),
        ),
        AiRefusal::Graded => {
            ApiError::AiConflict("AI_SESSION_GRADED", "this AI session is already graded")
        }
        AiRefusal::Stale => ApiError::AiConflict(
            "AI_SESSION_CHANGED",
            "the session changed while this request was processed; reload it",
        ),
        AiRefusal::NotAwaitingAnswer => ApiError::AiConflict(
            "AI_SESSION_DONE",
            "the interview has no open question; grade the session",
        ),
    }
}

/// Cards the interviewer can run: open cards with a 10-point rubric.
pub(crate) fn gradable(card: &Card) -> bool {
    card.card_type == CardType::Open
        && card
            .rubric
            .as_ref()
            .is_some_and(|r| r.criteria.iter().map(|c| i64::from(c.points)).sum::<i64>() == SCALE)
}

/// The card's topic name, the only card text a code-made follow-up may use (N-1).
fn topic_name<'a>(app: &'a AppState, card: &'a Card) -> &'a str {
    app.store
        .topic_name(&card.topic_id)
        .unwrap_or(&card.topic_id)
}

pub(crate) fn card(app: &AppState, id: &str) -> Result<Card, ApiError> {
    app.store
        .card(id)
        .cloned()
        .ok_or_else(|| ApiError::CardNotFound(id.to_owned()))
}

fn load(app: &AppState, id: i64) -> impl Future<Output = Result<AiSessionRow, ApiError>> {
    let review = app.review.clone();
    blocking(move || {
        review
            .db()
            .ai_session(id)?
            .ok_or(ApiError::AiSessionNotFound)
    })
}

/// One structured call, retried once if the answer does not parse (§5). A cut-off answer
/// ([`AiError::CutOff`]) is not retried: the same input gives the same cut.
pub(crate) async fn call<T: DeserializeOwned>(
    llm: &Llm,
    kind: CallKind,
    messages: &[ChatMessage],
    schema: &Value,
) -> Result<(T, ChatOutput), AiError> {
    let mut last = None;
    for _ in 0..2 {
        match llm.chat(kind, messages, schema).await {
            Ok(out) => match serde_json::from_value::<T>(out.value.clone()) {
                Ok(v) => return Ok((v, out)),
                Err(e) => {
                    last = Some(AiError::BadOutput(format!("shape: {:?}", e.classify())));
                }
            },
            Err(e @ AiError::BadOutput(_)) => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| AiError::BadOutput("no answer".into())))
}

// ---------- POST /api/ai/sessions ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CreateBody {
    card_id: String,
    mock_session_id: Option<i64>,
    /// Whiteboard reading (from `/api/ai/read`, as the candidate confirmed or corrected it).
    drawing: Option<String>,
    /// Hand-coding (B2): the server runs the hidden tests itself and keeps the result.
    coding: Option<CodingBody>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodingBody {
    problem: String,
    code: String,
}

/// A hand-coding session's code and what the hidden tests said (stored as JSON).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coding {
    pub problem: String,
    pub code: String,
    pub judge: JudgeResult,
}

fn coding_of(row: &AiSessionRow) -> Result<Option<Coding>, ApiError> {
    row.coding
        .as_deref()
        .map(|j| serde_json::from_str(j).map_err(|e| ApiError::storage(&e)))
        .transpose()
}

/// The judge socket and the hidden test for `problem` on `card`, after checking `code`.
fn judge_target<'a>(
    app: &'a AppState,
    llm: &'a Llm,
    card: &Card,
    problem: &str,
    code: &str,
    help: &str,
) -> Result<(&'a std::path::Path, &'a str), ApiError> {
    if code.trim().is_empty() || code.len() > judge::MAX_CODE_BYTES || has_control(code) {
        return Err(ApiError::InvalidBody(help.into()));
    }
    let socket = llm.judge_socket().ok_or(ApiError::JudgeUnavailable)?;
    let tests = app.store.judge_test(&card.id, problem).ok_or_else(|| {
        ApiError::InvalidBody(format!(
            "card {} has no hidden test for problem {problem:?}",
            card.id
        ))
    })?;
    Ok((socket, tests))
}

/// The prompt context of a session: its drawing and its code with the judge's summary.
fn context<'a>(
    row: &'a AiSessionRow,
    coding: Option<&'a Coding>,
    summary: Option<&'a str>,
) -> Context<'a> {
    Context {
        drawing: row.drawing.as_deref(),
        code: coding.map(|c| Code {
            source: &c.code,
            judge: summary,
        }),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QuestionView {
    target: String,
    text: String,
    from_model: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CreatedView {
    session_id: i64,
    card_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mock_session_id: Option<i64>,
    question: QuestionView,
    max_follow_ups: usize,
    min_follow_ups: usize,
    /// Hand-coding: what the hidden tests said about the submitted code (run by the server).
    #[serde(skip_serializing_if = "Option::is_none")]
    judge: Option<JudgeResult>,
}

pub async fn create(
    State(app): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<CreateBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    let Json(body) = body.map_err(|r| body_error(&r, CREATE_HELP))?;
    if !is_valid_id(&body.card_id) {
        return Err(ApiError::InvalidId);
    }
    let card = card(&app, &body.card_id)?;
    if !gradable(&card) {
        return Err(ApiError::InvalidBody(
            "the AI interviewer needs an open card with a 10-point rubric".into(),
        ));
    }
    let drawing = match body.drawing.as_deref().map(str::trim) {
        None => None,
        Some(d) if !d.is_empty() && d.chars().count() <= MAX_DRAWING_CHARS && !has_control(d) => {
            Some(d.to_owned())
        }
        Some(_) => return Err(ApiError::InvalidBody(CREATE_HELP.into())),
    };
    let coding = match &body.coding {
        None => None,
        Some(_) if drawing.is_some() => {
            return Err(ApiError::InvalidBody(
                "a session takes a drawing or code, not both".into(),
            ));
        }
        Some(c) => {
            let (socket, tests) =
                judge_target(&app, &llm, &card, &c.problem, &c.code, CREATE_HELP)?;
            let judge = judge::run(socket, &c.code, tests).await?;
            Some(Coding {
                problem: c.problem.clone(),
                code: c.code.clone(),
                judge,
            })
        }
    };
    let judge_view = coding.as_ref().map(|c| c.judge.clone());
    let coding = coding
        .map(|c| serde_json::to_string(&c))
        .transpose()
        .map_err(|e| ApiError::storage(&e))?;
    let question = card.prompt_md.trim().to_owned();
    let review = app.review.clone();
    let model = llm.model_name().to_owned();
    let (card_id, mock) = (body.card_id, body.mock_session_id);
    let view = blocking(move || {
        let now = review.now();
        let id = review
            .db()
            .create_ai_session(
                &card_id,
                mock,
                &model,
                &question,
                drawing.as_deref(),
                coding.as_deref(),
                now,
            )?
            .map_err(refused)?;
        tracing::info!(session = id, card = %card_id, "ai session started");
        Ok(CreatedView {
            session_id: id,
            card_id,
            mock_session_id: mock,
            question: QuestionView {
                target: Target::Main.to_string(),
                text: question,
                from_model: false,
            },
            max_follow_ups: MAX_FOLLOW_UPS,
            min_follow_ups: MIN_FOLLOW_UPS,
            judge: judge_view,
        })
    })
    .await?;
    Ok((StatusCode::CREATED, Json(view)).into_response())
}

// ---------- POST /api/ai/sessions/{id}/answers ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AnswerBody {
    text: String,
    /// Turns (questions + answers) the client has on screen. A retry after a lost response
    /// then cannot land on a question the client never saw.
    expected_turns: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AnsweredView {
    session_id: i64,
    /// The next question, or `null` when the interview is over (grade next).
    next: Option<QuestionView>,
    follow_ups_asked: usize,
}

pub async fn answer(
    State(app): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    body: Result<Json<AnswerBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    let id = session_id(&raw)?;
    let Json(body) = body.map_err(|r| body_error(&r, ANSWER_HELP))?;
    let text = body.text.trim().to_owned();
    if text.is_empty() || text.len() > MAX_ANSWER_BYTES || has_control(&text) {
        return Err(ApiError::InvalidBody(ANSWER_HELP.into()));
    }
    let row = load(&app, id).await?;
    if row.score.is_some() {
        return Err(refused(AiRefusal::Graded));
    }
    if body.expected_turns.is_some_and(|n| n != row.lines.len()) {
        return Err(refused(AiRefusal::Stale));
    }
    if !row.awaiting_answer() {
        return Err(refused(AiRefusal::NotAwaitingAnswer));
    }
    let card = card(&app, &row.card_id)?;
    let coding = coding_of(&row)?;
    let summary = coding.as_ref().map(|c| c.judge.summary_ko());
    let mut lines = row.transcript();
    lines.push(Line::Answer(text.clone()));
    let asked = row.asked();

    let next = if asked.len() >= MAX_FOLLOW_UPS {
        None
    } else {
        let turn = call::<TurnJudgment>(
            &llm,
            CallKind::Turn,
            &interviewer::turn_messages(
                &card,
                &lines,
                context(&row, coding.as_ref(), summary.as_deref()),
            ),
            &interviewer::turn_schema(&card),
        )
        .await;
        let j = match turn {
            Ok((j, _)) => j,
            // The turn only steers the questions (the grade call scores). A cut-off answer
            // gives no usable claim, so none is used: every criterion counts as missing and
            // the code picks the question (card follow-up, then probeKo), not a 502.
            Err(AiError::CutOff) => {
                tracing::warn!(
                    session = id,
                    card = %card.id,
                    "turn cut off at num_predict or empty; the code picks the next question"
                );
                TurnJudgment::default()
            }
            Err(e) => return Err(e.into()),
        };
        let citable = interviewer::citable(&lines, coding.as_ref().map(|c| c.code.as_str()));
        let cov = interviewer::verify_turn(&card, &citable, &j);
        interviewer::select_next(&card, &cov, &asked, topic_name(&app, &card)).map(|n| {
            NextQuestion {
                target: n.target,
                text: n.question,
                from_model: n.from_model,
            }
        })
    };

    let review = app.review.clone();
    let expected = row.lines.len();
    let stored = next.clone();
    blocking(move || {
        let now = review.now();
        review
            .db()
            .append_ai_answer(id, expected, &text, stored.as_ref(), now)?
            .map_err(refused)
    })
    .await?;
    let follow_ups_asked = asked.len() + usize::from(next.is_some());
    tracing::info!(
        session = id,
        follow_ups_asked,
        done = next.is_none(),
        "ai answer"
    );
    Ok(Json(AnsweredView {
        session_id: id,
        next: next.map(|n| QuestionView {
            target: n.target.to_string(),
            text: n.text,
            from_model: n.from_model,
        }),
        follow_ups_asked,
    })
    .into_response())
}

// ---------- POST /api/ai/sessions/{id}/grade ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GradedView {
    session_id: i64,
    /// Served from a stored result with the same card, rubric, transcript and model digest.
    cached: bool,
    #[serde(flatten)]
    score: Score,
}

/// GRADER D6 key, with the model digest (a re-pulled model may grade differently). The
/// input is JSON of typed values, so no answer text can pose as a turn boundary.
fn cache_key(card: &Card, lines: &[Line], row: &AiSessionRow, digest: &str) -> String {
    let turns: Vec<(&str, String, &str)> = lines
        .iter()
        .map(|l| match l {
            Line::Question { target, text } => ("q", target.to_string(), text.as_str()),
            Line::Answer(a) => ("a", String::new(), a.as_str()),
        })
        .collect();
    let input = serde_json::json!({
        "v": 3,
        "card": card.id,
        "cardBlock": interviewer::card_block(card),
        "drawing": row.drawing,
        "coding": row.coding,
        "turns": turns,
        "digest": digest,
    });
    let h = Sha256::digest(input.to_string().as_bytes());
    h.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn parse_score(json: &str) -> Result<Score, ApiError> {
    serde_json::from_str(json).map_err(|e| ApiError::storage(&e))
}

pub async fn grade(
    State(app): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    let id = session_id(&raw)?;
    let row = load(&app, id).await?;
    if let Some(s) = &row.score {
        return Ok(Json(GradedView {
            session_id: id,
            cached: true,
            score: parse_score(s)?,
        })
        .into_response());
    }
    let lines = row.transcript();
    let answers = interviewer::answers_text(&lines);
    if answers.is_empty() {
        return Err(ApiError::AiConflict(
            "AI_NOTHING_ANSWERED",
            "answer the question before grading",
        ));
    }
    // A question is open: grading now may only skip the rest after the minimum follow-ups.
    let answered_follow_ups = row.asked().len() - usize::from(row.awaiting_answer());
    if row.awaiting_answer() && answered_follow_ups < MIN_FOLLOW_UPS {
        return Err(ApiError::AiConflict(
            "AI_SESSION_OPEN",
            "answer at least the minimum follow-up questions before grading",
        ));
    }
    let card = card(&app, &row.card_id)?;
    let coding = coding_of(&row)?;
    let citable = interviewer::citable(&lines, coding.as_ref().map(|c| c.code.as_str()));
    let digest = llm.model().await?.digest;
    let key = cache_key(&card, &lines, &row, &digest);
    let cached = {
        let (review, key) = (app.review.clone(), key.clone());
        blocking(move || Ok(review.db().cached_ai_score(&key)?)).await?
    };
    let (score, json, was_cached) = if let Some(json) = cached {
        (parse_score(&json)?, json, true)
    } else {
        let (j, out) = call::<GradeJudgment>(
            &llm,
            CallKind::Grade,
            &interviewer::grade_messages(&card, &lines, coding.as_ref().map(|c| c.code.as_str())),
            &interviewer::grade_schema(&card),
        )
        .await?;
        // The model changed around the call; do not file this under the old digest. (Checked
        // before and after: a re-tag between the two lookups and inference is not caught.)
        if out.model.digest != digest || llm.model().await?.digest != digest {
            return Err(AiError::Unavailable("model digest changed during grading".into()).into());
        }
        let score = interviewer::score(&card, &citable, &j).map_err(|e| ApiError::storage(&e))?;
        let json = serde_json::to_string(&score).map_err(|e| ApiError::storage(&e))?;
        (score, json, false)
    };
    let review = app.review.clone();
    let readiness = score.readiness_score;
    let expected = row.lines.len();
    let stored = blocking(move || {
        let now = review.now();
        Ok(review
            .db()
            .store_ai_score(id, expected, &key, &digest, readiness, &json, now)?)
    })
    .await?;
    match stored {
        Ok(()) => {}
        // A concurrent grade of the same session won: serve its result.
        Err(AiRefusal::Graded) => {
            let row = load(&app, id).await?;
            if let Some(s) = &row.score {
                return Ok(Json(GradedView {
                    session_id: id,
                    cached: true,
                    score: parse_score(s)?,
                })
                .into_response());
            }
            return Err(refused(AiRefusal::Graded));
        }
        Err(r) => return Err(refused(r)),
    }
    tracing::info!(
        session = id,
        total = score.total,
        readiness,
        cached = was_cached,
        "ai graded"
    );
    Ok(Json(GradedView {
        session_id: id,
        cached: was_cached,
        score,
    })
    .into_response())
}

// ---------- GET / DELETE /api/ai/sessions/{id} ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TurnView {
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<String>,
    text: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    from_model: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionView {
    session_id: i64,
    card_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mock_session_id: Option<i64>,
    model: String,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    drawing: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    coding: Option<Coding>,
    turns: Vec<TurnView>,
    awaiting_answer: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    score: Option<Score>,
}

pub async fn get_session(
    State(app): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    llm(&app)?;
    let id = session_id(&raw)?;
    let row = load(&app, id).await?;
    let score = row.score.as_deref().map(parse_score).transpose()?;
    let coding = coding_of(&row)?;
    Ok(Json(SessionView {
        coding,
        session_id: row.id,
        awaiting_answer: row.awaiting_answer() && score.is_none(),
        card_id: row.card_id,
        mock_session_id: row.mock_session_id,
        model: row.model,
        created_at: iso(row.created_at),
        drawing: row.drawing,
        turns: row
            .lines
            .into_iter()
            .map(|(l, from_model)| match l {
                Line::Question { target, text } => TurnView {
                    kind: "question",
                    target: Some(target.to_string()),
                    text,
                    from_model,
                },
                Line::Answer(text) => TurnView {
                    kind: "answer",
                    target: None,
                    text,
                    from_model: false,
                },
            })
            .collect(),
        score,
    })
    .into_response())
}

pub async fn delete_session(
    State(app): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    llm(&app)?;
    let id = session_id(&raw)?;
    let review = app.review.clone();
    let deleted = blocking(move || Ok(review.db().delete_ai_session(id)?)).await?;
    if !deleted {
        return Err(ApiError::AiSessionNotFound);
    }
    tracing::info!(session = id, "ai session deleted");
    Ok(StatusCode::NO_CONTENT.into_response())
}

// ---------- POST /api/ai/read (whiteboard, B1) ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ReadBody {
    card_id: String,
    /// Base64 (standard alphabet) JPEG or PNG. Never stored or logged (decision 5).
    image: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadView {
    card_id: String,
    /// What the model read. Shown to the candidate to confirm or correct before the interview.
    drawing_summary: String,
}

// ---------- POST /api/ai/judge (B2) ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct JudgeBody {
    card_id: String,
    problem: String,
    code: String,
}

/// Runs code against a problem's hidden tests, without a session (the candidate may run as
/// often as they like before starting the interview). The code is never logged.
pub async fn run_judge(
    State(app): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<JudgeBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    let Json(body) = body.map_err(|r| body_error(&r, JUDGE_HELP))?;
    if !is_valid_id(&body.card_id) {
        return Err(ApiError::InvalidId);
    }
    let card = card(&app, &body.card_id)?;
    let (socket, tests) = judge_target(&app, &llm, &card, &body.problem, &body.code, JUDGE_HELP)?;
    let result = judge::run(socket, &body.code, tests).await?;
    tracing::info!(
        card = %card.id,
        problem = %body.problem,
        passed = result.passed,
        total = result.total,
        "judge run"
    );
    Ok(Json(result).into_response())
}

/// Longest side accepted (pixels). The web re-encodes to 1600; this bounds what the model
/// server must decode for a direct API caller (a small file can declare a huge canvas).
pub const MAX_IMAGE_SIDE: u32 = 4096;

/// Kind and declared size from the header: PNG `IHDR`, JPEG first `SOFn`. `None` when the
/// header is missing or truncated. Pixel data is not decoded (the model server does that).
fn image_kind(bytes: &[u8]) -> Option<(&'static str, u32, u32)> {
    let be16 = |i: usize| {
        Some(u32::from(u16::from_be_bytes([
            *bytes.get(i)?,
            *bytes.get(i + 1)?,
        ])))
    };
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        if bytes.get(12..16)? != b"IHDR" {
            return None;
        }
        let be32 = |i: usize| Some(u32::from_be_bytes(bytes.get(i..i + 4)?.try_into().ok()?));
        return Some(("png", be32(16)?, be32(20)?));
    }
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    loop {
        if *bytes.get(i)? != 0xFF {
            return None;
        }
        let marker = *bytes.get(i + 1)?;
        match marker {
            0xFF => i += 1, // fill byte
            // SOF0..SOF15 except DHT (C4), JPG (C8), DAC (CC): the first frame header wins.
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                if be16(i + 2)? < 8 {
                    return None;
                }
                return Some(("jpeg", be16(i + 7)?, be16(i + 5)?));
            }
            // Only segments that carry a length may be skipped before the frame header (DHT,
            // DAC, DQT, DRI, APPn, COM). Anything else (stuffed `FF 00`, RSTn, a second SOI,
            // reserved markers, SOS, EOI) is refused, so no decoder can disagree about which
            // SOF is the real one.
            0xC4 | 0xCC | 0xDB | 0xDD | 0xE0..=0xEF | 0xFE => {
                let len = be16(i + 2)?;
                if len < 2 {
                    return None;
                }
                i += 2 + usize::try_from(len).ok()?;
            }
            _ => return None,
        }
    }
}

pub async fn read(
    State(app): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ReadBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    authorize(&app.review, &headers)?;
    let llm = llm(&app)?;
    let Json(body) = body.map_err(|r| body_error(&r, READ_HELP))?;
    if !is_valid_id(&body.card_id) {
        return Err(ApiError::InvalidId);
    }
    let card = card(&app, &body.card_id)?;
    if !gradable(&card) {
        return Err(ApiError::InvalidBody(
            "the AI interviewer needs an open card with a 10-point rubric".into(),
        ));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(body.image.as_bytes())
        .map_err(|_| ApiError::InvalidBody(READ_HELP.into()))?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(ApiError::PayloadTooLarge);
    }
    let Some((kind, width, height)) = image_kind(&bytes) else {
        return Err(ApiError::InvalidBody("image must be JPEG or PNG".into()));
    };
    if width == 0 || height == 0 || width.max(height) > MAX_IMAGE_SIDE {
        return Err(ApiError::InvalidBody(format!(
            "image must be at most {MAX_IMAGE_SIDE} px on its longest side"
        )));
    }
    let size = bytes.len();
    drop(bytes);
    let (j, _) = call::<ReadJudgment>(
        &llm,
        CallKind::Read,
        &interviewer::read_messages(&card, body.image),
        &interviewer::read_schema(),
    )
    .await?;
    let summary: String = j
        .drawing_summary_ko
        .trim()
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .take(MAX_DRAWING_CHARS)
        .collect();
    if summary.is_empty() {
        return Err(AiError::BadOutput("empty drawing summary".into()).into());
    }
    tracing::info!(card = %card.id, kind, bytes = size, "ai drawing read");
    Ok(Json(ReadView {
        card_id: card.id,
        drawing_summary: summary,
    })
    .into_response())
}
