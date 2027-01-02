//! AI interviewer storage (migration 3, `docs/API.md` §8.3). Same rules as the rest of the
//! database: every value is bound, every write that checks state does so in its transaction.

use chrono::{DateTime, Utc};
use rusqlite::{OptionalExtension, TransactionBehavior, params};

use super::db::{Db, DbError, from_ms, ms};
use crate::ai::interviewer::{Line, Target};

/// A stored AI session with its transcript in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiSessionRow {
    pub id: i64,
    pub card_id: String,
    pub mock_session_id: Option<i64>,
    pub model: String,
    pub created_at: DateTime<Utc>,
    /// The whiteboard reading the candidate confirmed or corrected (B1). Context for questions
    /// only: never a source of scoring quotes.
    pub drawing: Option<String>,
    /// Hand-coding (B2): `{problem, code, judge}` JSON (`ai::session::Coding`). The code is the
    /// candidate's answer (citable); the judge result is what the server ran.
    pub coding: Option<String>,
    /// `(line, from_model)`: whether a question came from the model or the card.
    pub lines: Vec<(Line, bool)>,
    /// The stored score JSON (`interviewer::Score`), once graded.
    pub score: Option<String>,
}

impl AiSessionRow {
    /// Targets of the follow-up questions asked so far (the main question excluded).
    #[must_use]
    pub fn asked(&self) -> Vec<Target> {
        self.lines
            .iter()
            .filter_map(|(l, _)| match l {
                Line::Question { target, .. } if *target != Target::Main => Some(target.clone()),
                _ => None,
            })
            .collect()
    }

    #[must_use]
    pub fn transcript(&self) -> Vec<Line> {
        self.lines.iter().map(|(l, _)| l.clone()).collect()
    }

    /// The last line is a question waiting for its answer.
    #[must_use]
    pub fn awaiting_answer(&self) -> bool {
        matches!(self.lines.last(), Some((Line::Question { .. }, _)))
    }
}

/// Why an AI session write was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiRefusal {
    NoSession,
    /// A mock session was named that does not exist, is finished, or lacks the card.
    MockMismatch,
    Graded,
    /// The transcript changed since it was read (another request got there first).
    Stale,
    NotAwaitingAnswer,
}

pub type AiWrite<T> = Result<Result<T, AiRefusal>, DbError>;

/// A question to append after an answer.
#[derive(Debug, Clone)]
pub struct NextQuestion {
    pub target: Target,
    pub text: String,
    pub from_model: bool,
}

fn insert_line(
    tx: &rusqlite::Transaction<'_>,
    session: i64,
    seq: usize,
    line: &Line,
    from_model: bool,
    now: DateTime<Utc>,
) -> Result<(), DbError> {
    let (kind, target, text) = match line {
        Line::Question { target, text } => ("question", Some(target.to_string()), text.as_str()),
        Line::Answer(a) => ("answer", None, a.as_str()),
    };
    tx.execute(
        "INSERT INTO ai_turn (session_id, seq, kind, target, text, from_model, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            session,
            i64::try_from(seq).expect("few turns"),
            kind,
            target,
            text,
            i64::from(from_model),
            ms(now)
        ],
    )?;
    Ok(())
}

impl Db {
    /// Starts a session with the card's main question.
    #[allow(clippy::too_many_arguments)]
    pub fn create_ai_session(
        &mut self,
        card_id: &str,
        mock_session_id: Option<i64>,
        model: &str,
        question: &str,
        drawing: Option<&str>,
        coding: Option<&str>,
        now: DateTime<Utc>,
    ) -> AiWrite<i64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(m) = mock_session_id {
            let ok: Option<i64> = tx
                .query_row(
                    "SELECT 1 FROM mock_session s JOIN mock_item i ON i.session_id = s.id
                     WHERE s.id = ?1 AND s.finished_at IS NULL AND i.card_id = ?2",
                    params![m, card_id],
                    |r| r.get(0),
                )
                .optional()?;
            if ok.is_none() {
                return Ok(Err(AiRefusal::MockMismatch));
            }
        }
        tx.execute(
            "INSERT INTO ai_session (card_id, mock_session_id, model, created_at, drawing, coding)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![card_id, mock_session_id, model, ms(now), drawing, coding],
        )?;
        let id = tx.last_insert_rowid();
        let main = Line::Question {
            target: Target::Main,
            text: question.to_owned(),
        };
        insert_line(&tx, id, 0, &main, false, now)?;
        tx.commit()?;
        Ok(Ok(id))
    }

    pub fn ai_session(&self, id: i64) -> Result<Option<AiSessionRow>, DbError> {
        type Head = (
            String,
            Option<i64>,
            String,
            i64,
            Option<String>,
            Option<String>,
        );
        let head: Option<Head> = self
            .conn
            .query_row(
                "SELECT card_id, mock_session_id, model, created_at, drawing, coding
                 FROM ai_session WHERE id = ?1",
                params![id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .optional()?;
        let Some((card_id, mock_session_id, model, created, drawing, coding)) = head else {
            return Ok(None);
        };
        let mut stmt = self.conn.prepare_cached(
            "SELECT kind, target, text, from_model FROM ai_turn WHERE session_id = ?1 ORDER BY seq",
        )?;
        let rows = stmt.query_map(params![id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })?;
        let mut lines = Vec::new();
        for row in rows {
            let (kind, target, text, from_model) = row?;
            let line = match (kind.as_str(), target) {
                ("answer", _) => Line::Answer(text),
                ("question", Some(t)) => Line::Question {
                    target: Target::parse(&t).ok_or_else(|| DbError::Corrupt {
                        table: "ai_turn",
                        detail: format!("target {t:?}"),
                    })?,
                    text,
                },
                (k, _) => {
                    return Err(DbError::Corrupt {
                        table: "ai_turn",
                        detail: format!("kind {k:?}"),
                    });
                }
            };
            lines.push((line, from_model == 1));
        }
        let score: Option<String> = self
            .conn
            .query_row(
                "SELECT result FROM ai_score WHERE session_id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(Some(AiSessionRow {
            id,
            card_id,
            mock_session_id,
            model,
            created_at: from_ms("ai_session", created)?,
            drawing,
            coding,
            lines,
            score,
        }))
    }

    /// Appends an answer (and the next question, if any). `expected_lines` is the transcript
    /// length the caller built its model prompt from; a different length means another request
    /// changed the session meanwhile.
    pub fn append_ai_answer(
        &mut self,
        id: i64,
        expected_lines: usize,
        answer: &str,
        next: Option<&NextQuestion>,
        now: DateTime<Utc>,
    ) -> AiWrite<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let state: Option<(i64, Option<String>, Option<i64>)> = tx
            .query_row(
                "SELECT (SELECT count(*) FROM ai_turn WHERE session_id = ?1),
                        (SELECT kind FROM ai_turn WHERE session_id = ?1 ORDER BY seq DESC LIMIT 1),
                        (SELECT 1 FROM ai_score WHERE session_id = ?1)
                 FROM ai_session WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((count, last_kind, graded)) = state else {
            return Ok(Err(AiRefusal::NoSession));
        };
        if graded.is_some() {
            return Ok(Err(AiRefusal::Graded));
        }
        if usize::try_from(count).ok() != Some(expected_lines) {
            return Ok(Err(AiRefusal::Stale));
        }
        if last_kind.as_deref() != Some("question") {
            return Ok(Err(AiRefusal::NotAwaitingAnswer));
        }
        insert_line(
            &tx,
            id,
            expected_lines,
            &Line::Answer(answer.to_owned()),
            false,
            now,
        )?;
        if let Some(n) = next {
            let q = Line::Question {
                target: n.target.clone(),
                text: n.text.clone(),
            };
            insert_line(&tx, id, expected_lines + 1, &q, n.from_model, now)?;
        }
        tx.commit()?;
        Ok(Ok(()))
    }

    /// A score stored by any session under this cache key (GRADER D6).
    pub fn cached_ai_score(&self, cache_key: &str) -> Result<Option<String>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT result FROM ai_score WHERE cache_key = ?1 ORDER BY graded_at LIMIT 1",
                params![cache_key],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Stores the score of a session; refuses a second one (the first stays).
    /// Stores the score of the transcript that had `expected_lines` lines when it was read.
    #[allow(clippy::too_many_arguments)]
    pub fn store_ai_score(
        &mut self,
        id: i64,
        expected_lines: usize,
        cache_key: &str,
        model_digest: &str,
        readiness_score: u8,
        result: &str,
        now: DateTime<Utc>,
    ) -> AiWrite<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let count: Option<i64> = tx
            .query_row(
                "SELECT (SELECT count(*) FROM ai_turn WHERE session_id = ?1) FROM ai_session WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(count) = count else {
            return Ok(Err(AiRefusal::NoSession));
        };
        let graded: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM ai_score WHERE session_id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        if graded.is_some() {
            return Ok(Err(AiRefusal::Graded));
        }
        // An answer landed while this score was computed: it did not see that answer.
        if usize::try_from(count).ok() != Some(expected_lines) {
            return Ok(Err(AiRefusal::Stale));
        }
        tx.execute(
            "INSERT INTO ai_score (session_id, cache_key, model_digest, readiness_score, result, graded_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, cache_key, model_digest, readiness_score, result, ms(now)],
        )?;
        tx.commit()?;
        Ok(Ok(()))
    }

    /// Deletes a session, its transcript and score. `false` if there was none.
    pub fn delete_ai_session(&mut self, id: i64) -> Result<bool, DbError> {
        Ok(self
            .conn
            .execute("DELETE FROM ai_session WHERE id = ?1", params![id])?
            > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2027, 1, 1, 3, 0, 0).unwrap()
    }

    #[test]
    fn session_round_trip_and_stale_writes() {
        let mut db = Db::open_in_memory().unwrap();
        let id = db
            .create_ai_session("c1", None, "gemma4:12b", "설명하세요", None, None, now())
            .unwrap()
            .unwrap();
        let next = NextQuestion {
            target: Target::Criterion("c2".into()),
            text: "왜요?".into(),
            from_model: true,
        };
        db.append_ai_answer(id, 1, "답", Some(&next), now())
            .unwrap()
            .unwrap();
        // Built from a 1-line transcript, but it has 3 now.
        assert_eq!(
            db.append_ai_answer(id, 1, "또", None, now()).unwrap(),
            Err(AiRefusal::Stale)
        );
        db.append_ai_answer(id, 3, "두 번째 답", None, now())
            .unwrap()
            .unwrap();
        assert_eq!(
            db.append_ai_answer(id, 4, "세 번째", None, now()).unwrap(),
            Err(AiRefusal::NotAwaitingAnswer)
        );
        let row = db.ai_session(id).unwrap().unwrap();
        assert_eq!(row.lines.len(), 4);
        assert_eq!(row.asked(), vec![Target::Criterion("c2".into())]);
        assert!(row.lines[2].1, "model question flag");
        assert!(!row.awaiting_answer());

        // Graded from a 2-line read while the transcript has 4: refused.
        assert_eq!(
            db.store_ai_score(id, 2, "k", "d", 3, "{}", now()).unwrap(),
            Err(AiRefusal::Stale)
        );
        db.store_ai_score(id, 4, "k", "d", 3, "{}", now())
            .unwrap()
            .unwrap();
        assert_eq!(
            db.store_ai_score(id, 4, "k", "d", 4, "{}", now()).unwrap(),
            Err(AiRefusal::Graded)
        );
        assert_eq!(db.cached_ai_score("k").unwrap().as_deref(), Some("{}"));
        assert!(db.delete_ai_session(id).unwrap());
        assert!(db.ai_session(id).unwrap().is_none());
        assert!(
            db.cached_ai_score("k").unwrap().is_none(),
            "score deleted with the session"
        );
    }

    #[test]
    fn mock_link_is_checked() {
        let mut db = Db::open_in_memory().unwrap();
        let m = db
            .create_mock_session("sd", 1, None, now(), &["c1"])
            .unwrap();
        assert_eq!(
            db.create_ai_session("c2", Some(m), "x", "q", None, None, now())
                .unwrap(),
            Err(AiRefusal::MockMismatch)
        );
        let ai = db
            .create_ai_session("c1", Some(m), "x", "q", Some("캐시 → DB"), None, now())
            .unwrap()
            .unwrap();
        let r = crate::review::Rating::Good;
        let sched = crate::review::Scheduler::default();
        // Ungraded AI session: refused.
        assert_eq!(
            db.record_mock_answer_with_ai(m, "c1", true, r, 5, Some(ai), now(), |p| sched.review(
                p,
                r,
                now()
            ))
            .unwrap()
            .unwrap_err(),
            crate::review::MockRefusal::AiSessionMismatch
        );
        db.store_ai_score(ai, 1, "k", "d", 4, "{}", now())
            .unwrap()
            .unwrap();
        db.record_mock_answer_with_ai(m, "c1", true, r, 5, Some(ai), now(), |p| {
            sched.review(p, r, now())
        })
        .unwrap()
        .unwrap();
        let answers = db.mock_answers().unwrap();
        assert_eq!((answers[0].self_score, answers[0].ai_score), (3, Some(4)));
        // Deleting the AI session keeps the accepted number.
        db.delete_ai_session(ai).unwrap();
        assert_eq!(db.mock_answers().unwrap()[0].ai_score, Some(4));
    }
}
