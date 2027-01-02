//! Presentation practice storage (migration 6, `docs/API.md` §8.4). Text only: the audio is
//! never stored (decision 5).

use chrono::{DateTime, Utc};
use rusqlite::{OptionalExtension, params};

use super::db::{Db, DbError, from_ms, ms};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentationRow {
    pub id: i64,
    pub card_id: Option<String>,
    pub topic: Option<String>,
    /// `audio` or `text`.
    pub source: String,
    /// `stt::Transcript` JSON.
    pub transcript: String,
    /// `presentation::Timing` JSON.
    pub timing: String,
    pub model: String,
    /// `presentation::Evaluation` JSON, once evaluated.
    pub result: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// A new presentation's fields (all already checked by the route).
pub struct NewPresentation<'a> {
    pub card_id: Option<&'a str>,
    pub topic: Option<&'a str>,
    pub source: &'a str,
    pub transcript: &'a str,
    pub timing: &'a str,
    pub model: &'a str,
}

impl Db {
    pub fn create_presentation(
        &mut self,
        p: &NewPresentation<'_>,
        now: DateTime<Utc>,
    ) -> Result<i64, DbError> {
        self.conn.execute(
            "INSERT INTO ai_presentation (card_id, topic, source, transcript, timing, model, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![p.card_id, p.topic, p.source, p.transcript, p.timing, p.model, ms(now)],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn presentation(&self, id: i64) -> Result<Option<PresentationRow>, DbError> {
        type Raw = (
            Option<String>,
            Option<String>,
            String,
            String,
            String,
            String,
            Option<String>,
            i64,
        );
        let raw: Option<Raw> = self
            .conn
            .query_row(
                "SELECT card_id, topic, source, transcript, timing, model, result, created_at
                 FROM ai_presentation WHERE id = ?1",
                params![id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ))
                },
            )
            .optional()?;
        let Some((card_id, topic, source, transcript, timing, model, result, created)) = raw else {
            return Ok(None);
        };
        Ok(Some(PresentationRow {
            id,
            card_id,
            topic,
            source,
            transcript,
            timing,
            model,
            result,
            created_at: from_ms("ai_presentation", created)?,
        }))
    }

    /// Stores the evaluation unless one is already there (a concurrent evaluate won). Returns
    /// the stored result either way, or `None` if the presentation was deleted meanwhile.
    pub fn save_presentation_result(
        &mut self,
        id: i64,
        result: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<String>, DbError> {
        self.conn.execute(
            "UPDATE ai_presentation SET result = ?2, evaluated_at = ?3 WHERE id = ?1 AND result IS NULL",
            params![id, result, ms(now)],
        )?;
        Ok(self
            .conn
            .query_row(
                "SELECT result FROM ai_presentation WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?
            .flatten())
    }

    pub fn delete_presentation(&mut self, id: i64) -> Result<bool, DbError> {
        Ok(self
            .conn
            .execute("DELETE FROM ai_presentation WHERE id = ?1", params![id])?
            > 0)
    }
}
