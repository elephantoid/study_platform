//! `SQLite` storage for review state (`docs/API.md` §4.1).
//!
//! Only user state lives here, keyed by card id; card content stays in `content/`. Every
//! statement binds its values (`?1`…); no SQL is built from request data.

use std::collections::HashMap;
use std::path::Path;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use super::fsrs::{CardState, Rating, State};

/// Applied in order; `PRAGMA user_version` = number of applied entries. Append only: never
/// edit a migration that has shipped.
const MIGRATIONS: &[&str] = &[
    // 1: per-card FSRS state + append-only review log.
    "CREATE TABLE review_card (
        card_id        TEXT    PRIMARY KEY CHECK (length(card_id) BETWEEN 1 AND 80),
        state          INTEGER NOT NULL CHECK (state BETWEEN 0 AND 3),
        due            INTEGER NOT NULL,
        stability      REAL    NOT NULL,
        difficulty     REAL    NOT NULL,
        elapsed_days   INTEGER NOT NULL,
        scheduled_days INTEGER NOT NULL,
        reps           INTEGER NOT NULL,
        lapses         INTEGER NOT NULL,
        last_review    INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE review_log (
        id             INTEGER PRIMARY KEY AUTOINCREMENT,
        card_id        TEXT    NOT NULL CHECK (length(card_id) BETWEEN 1 AND 80),
        rating         INTEGER NOT NULL CHECK (rating BETWEEN 1 AND 4),
        state_before   INTEGER NOT NULL CHECK (state_before BETWEEN 0 AND 3),
        state_after    INTEGER NOT NULL CHECK (state_after BETWEEN 0 AND 3),
        elapsed_days   INTEGER NOT NULL,
        scheduled_days INTEGER NOT NULL,
        stability      REAL    NOT NULL,
        difficulty     REAL    NOT NULL,
        due            INTEGER NOT NULL,
        reviewed_at    INTEGER NOT NULL
    ) STRICT;
    CREATE INDEX review_log_card ON review_log (card_id, reviewed_at);
    CREATE INDEX review_log_time ON review_log (reviewed_at);",
    // 2: mock interview sessions (docs/API.md §6). Kept apart from the FSRS tables: a mock
    // score is "how good was this as an interview answer", not "did I remember it".
    "CREATE TABLE mock_session (
        id             INTEGER PRIMARY KEY AUTOINCREMENT,
        domain         TEXT    NOT NULL CHECK (length(domain) BETWEEN 1 AND 40),
        seed           INTEGER NOT NULL,
        time_limit_sec INTEGER CHECK (time_limit_sec BETWEEN 60 AND 14400),
        started_at     INTEGER NOT NULL,
        finished_at    INTEGER
    ) STRICT;
    CREATE TABLE mock_item (
        session_id     INTEGER NOT NULL REFERENCES mock_session (id),
        position       INTEGER NOT NULL CHECK (position >= 0),
        card_id        TEXT    NOT NULL CHECK (length(card_id) BETWEEN 1 AND 80),
        PRIMARY KEY (session_id, position),
        UNIQUE (session_id, card_id)
    ) STRICT;
    CREATE TABLE mock_answer (
        session_id     INTEGER NOT NULL REFERENCES mock_session (id),
        card_id        TEXT    NOT NULL CHECK (length(card_id) BETWEEN 1 AND 80),
        self_score     INTEGER NOT NULL CHECK (self_score BETWEEN 1 AND 4),
        elapsed_sec    INTEGER NOT NULL CHECK (elapsed_sec BETWEEN 0 AND 86400),
        answered_at    INTEGER NOT NULL,
        PRIMARY KEY (session_id, card_id),
        FOREIGN KEY (session_id, card_id) REFERENCES mock_item (session_id, card_id)
    ) STRICT;
    CREATE INDEX mock_answer_time ON mock_answer (answered_at);",
    // 3: AI interviewer sessions (docs/API.md §8.3). The transcript and score live here;
    // `mock_answer.ai_score` keeps the 1–4 number the owner accepted for a mock card, so it
    // survives deleting the AI session. No images or audio are stored (decision 5).
    "CREATE TABLE ai_session (
        id              INTEGER PRIMARY KEY AUTOINCREMENT,
        card_id         TEXT    NOT NULL CHECK (length(card_id) BETWEEN 1 AND 80),
        mock_session_id INTEGER REFERENCES mock_session (id),
        model           TEXT    NOT NULL CHECK (length(model) BETWEEN 1 AND 200),
        created_at      INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE ai_turn (
        session_id      INTEGER NOT NULL REFERENCES ai_session (id) ON DELETE CASCADE,
        seq             INTEGER NOT NULL CHECK (seq >= 0),
        kind            TEXT    NOT NULL CHECK (kind IN ('question', 'answer')),
        target          TEXT,
        text            TEXT    NOT NULL CHECK (length(text) BETWEEN 1 AND 20000),
        from_model      INTEGER NOT NULL CHECK (from_model IN (0, 1)),
        created_at      INTEGER NOT NULL,
        PRIMARY KEY (session_id, seq)
    ) STRICT;
    CREATE TABLE ai_score (
        session_id      INTEGER PRIMARY KEY REFERENCES ai_session (id) ON DELETE CASCADE,
        cache_key       TEXT    NOT NULL,
        model_digest    TEXT    NOT NULL,
        readiness_score INTEGER NOT NULL CHECK (readiness_score BETWEEN 1 AND 4),
        result          TEXT    NOT NULL,
        graded_at       INTEGER NOT NULL
    ) STRICT;
    CREATE INDEX ai_score_cache ON ai_score (cache_key);
    ALTER TABLE mock_answer ADD COLUMN ai_score INTEGER CHECK (ai_score BETWEEN 1 AND 4);",
    // 4: whiteboard reading (B1). Text only: the image is never stored (decision 5).
    "ALTER TABLE ai_session ADD COLUMN drawing TEXT
        CHECK (drawing IS NULL OR length(drawing) BETWEEN 1 AND 4000);",
    // 5: hand-coding (B2): `{problem, code, judge}` JSON, the judge result computed by the server.
    "ALTER TABLE ai_session ADD COLUMN coding TEXT
        CHECK (coding IS NULL OR length(coding) BETWEEN 2 AND 65536);",
    // 6: presentation practice (C1). The transcript (whisper segments, or the typed talk as one
    // segment) and the timing the code measured; never the audio (decision 5).
    "CREATE TABLE ai_presentation (
        id             INTEGER PRIMARY KEY AUTOINCREMENT,
        card_id        TEXT    CHECK (card_id IS NULL OR length(card_id) BETWEEN 1 AND 80),
        topic          TEXT    CHECK (topic IS NULL OR length(topic) BETWEEN 1 AND 200),
        source         TEXT    NOT NULL CHECK (source IN ('audio', 'text')),
        transcript     TEXT    NOT NULL CHECK (length(transcript) BETWEEN 2 AND 262144),
        timing         TEXT    NOT NULL CHECK (length(timing) BETWEEN 2 AND 65536),
        model          TEXT    NOT NULL CHECK (length(model) BETWEEN 1 AND 200),
        result         TEXT    CHECK (result IS NULL OR length(result) BETWEEN 2 AND 65536),
        created_at     INTEGER NOT NULL,
        evaluated_at   INTEGER,
        CHECK ((card_id IS NULL) <> (topic IS NULL))
    ) STRICT;",
];

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("cannot create the database directory {path}: {source}")]
    Dir {
        path: String,
        source: std::io::Error,
    },
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("database schema version {found} is newer than this server ({known})")]
    TooNew { found: i64, known: i64 },
    #[error("corrupt row in {table}: {detail}")]
    Corrupt { table: &'static str, detail: String },
}

/// One `review_log` row.
#[derive(Debug, Clone, PartialEq)]
pub struct LogRow {
    pub card_id: String,
    pub rating: u8,
    pub state_before: State,
    pub state_after: State,
    pub scheduled_days: i64,
    pub due: DateTime<Utc>,
    pub reviewed_at: DateTime<Utc>,
}

pub struct Db {
    pub(super) conn: Connection,
}

impl std::fmt::Debug for Db {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Db").finish_non_exhaustive()
    }
}

pub(super) fn ms(t: DateTime<Utc>) -> i64 {
    t.timestamp_millis()
}

pub(super) fn from_ms(table: &'static str, v: i64) -> Result<DateTime<Utc>, DbError> {
    DateTime::from_timestamp_millis(v).ok_or_else(|| DbError::Corrupt {
        table,
        detail: format!("timestamp {v} out of range"),
    })
}

fn state(table: &'static str, v: i64) -> Result<State, DbError> {
    State::from_number(v).ok_or_else(|| DbError::Corrupt {
        table,
        detail: format!("state {v}"),
    })
}

impl Db {
    /// Opens (creating if needed) the file and applies pending migrations.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|source| DbError::Dir {
                path: dir.display().to_string(),
                source,
            })?;
        }
        let conn = Connection::open(path)?;
        // WAL: readers never block the writer. Fine on local disks and k8s block volumes,
        // not on NFS (docs/API.md §4.1).
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Self::init(conn)
    }

    /// For tests: a private in-memory database.
    pub fn open_in_memory() -> Result<Self, DbError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, DbError> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        let mut db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&mut self) -> Result<(), DbError> {
        let known = i64::try_from(MIGRATIONS.len()).expect("few migrations");
        let found: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))?;
        if found > known {
            return Err(DbError::TooNew { found, known });
        }
        for (i, sql) in MIGRATIONS
            .iter()
            .enumerate()
            .skip(usize::try_from(found).unwrap_or(0))
        {
            let tx = self
                .conn
                .transaction_with_behavior(TransactionBehavior::Exclusive)?;
            tx.execute_batch(sql)?;
            tx.pragma_update(
                None,
                "user_version",
                i64::try_from(i + 1).expect("few migrations"),
            )?;
            tx.commit()?;
            tracing::info!(version = i + 1, "database migrated");
        }
        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64, DbError> {
        Ok(self
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))?)
    }

    /// `(state, due)` of every card that has been reviewed at least once.
    pub fn all_states(&self) -> Result<HashMap<String, (State, DateTime<Utc>)>, DbError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT card_id, state, due FROM review_card")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        let mut out = HashMap::new();
        for row in rows {
            let (id, s, due) = row?;
            out.insert(id, (state("review_card", s)?, from_ms("review_card", due)?));
        }
        Ok(out)
    }

    pub fn card_state(&self, card_id: &str) -> Result<Option<CardState>, DbError> {
        read_state(&self.conn, card_id)
    }

    /// Newest first.
    pub fn logs_for(&self, card_id: &str, limit: u32) -> Result<Vec<LogRow>, DbError> {
        self.logs(
            "SELECT card_id, rating, state_before, state_after, scheduled_days, due, reviewed_at
             FROM review_log WHERE card_id = ?1 ORDER BY id DESC LIMIT ?2",
            params![card_id, limit],
        )
    }

    /// Every review at or after `since`, oldest first.
    pub fn logs_since(&self, since: DateTime<Utc>) -> Result<Vec<LogRow>, DbError> {
        self.logs(
            "SELECT card_id, rating, state_before, state_after, scheduled_days, due, reviewed_at
             FROM review_log WHERE reviewed_at >= ?1 ORDER BY id",
            params![ms(since)],
        )
    }

    fn logs(&self, sql: &str, p: impl rusqlite::Params) -> Result<Vec<LogRow>, DbError> {
        let mut stmt = self.conn.prepare_cached(sql)?;
        let rows = stmt.query_map(p, |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (card_id, rating, before, after, sch, due, at) = row?;
            out.push(LogRow {
                card_id,
                rating: u8::try_from(rating)
                    .ok()
                    .filter(|r| (1..=4).contains(r))
                    .ok_or_else(|| DbError::Corrupt {
                        table: "review_log",
                        detail: format!("rating {rating}"),
                    })?,
                state_before: state("review_log", before)?,
                state_after: state("review_log", after)?,
                scheduled_days: sch,
                due: from_ms("review_log", due)?,
                reviewed_at: from_ms("review_log", at)?,
            });
        }
        Ok(out)
    }

    /// Review counts per card id (all time).
    pub fn review_counts(&self) -> Result<HashMap<String, i64>, DbError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT card_id, COUNT(*) FROM review_log GROUP BY card_id")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Reads the card's state, lets `schedule` compute the next one, and writes the new state
    /// plus a log row, all in one IMMEDIATE transaction.
    pub fn record_review(
        &mut self,
        card_id: &str,
        rating: Rating,
        now: DateTime<Utc>,
        schedule: impl FnOnce(Option<&CardState>) -> CardState,
    ) -> Result<CardState, DbError> {
        // IMMEDIATE takes the write lock before the read, so the read-modify-write cannot
        // interleave with another writer (another process on the same file included).
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let prev = read_state(&tx, card_id)?;
        finish(tx, card_id, rating, now, prev.as_ref(), schedule)
    }
}

/// A stored mock session (`mock_session` + its `mock_item` rows in position order).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockSessionRow {
    pub id: i64,
    pub domain: String,
    pub seed: i64,
    pub time_limit_sec: Option<i64>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub card_ids: Vec<String>,
}

/// One `mock_answer` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockAnswerRow {
    pub session_id: i64,
    pub card_id: String,
    pub self_score: u8,
    pub elapsed_sec: i64,
    pub answered_at: DateTime<Utc>,
    /// The AI interviewer's 1–4 score for this answer, when it was graded by one.
    pub ai_score: Option<u8>,
}

/// Why a mock write was refused. Checked inside the write transaction, so two requests
/// cannot both pass the check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MockRefusal {
    NoSession,
    Finished,
    NotInSession,
    /// The card of the session is no longer in the store (hidden or removed).
    CardGone,
    AlreadyAnswered,
    NothingAnswered,
    /// The AI session given with the answer is missing, ungraded, for another card, or tied to
    /// another mock session.
    AiSessionMismatch,
}

/// The result of a mock write: done, or refused for a reason the caller maps to an error.
pub type MockWrite<T> = Result<Result<T, MockRefusal>, DbError>;

impl Db {
    /// Stores a new session with its cards in order; returns its id.
    ///
    /// # Panics
    ///
    /// Never: a session has at most a few dozen cards.
    pub fn create_mock_session(
        &mut self,
        domain: &str,
        seed: i64,
        time_limit_sec: Option<i64>,
        now: DateTime<Utc>,
        card_ids: &[&str],
    ) -> Result<i64, DbError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO mock_session (domain, seed, time_limit_sec, started_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![domain, seed, time_limit_sec, ms(now)],
        )?;
        let id = tx.last_insert_rowid();
        for (pos, card) in card_ids.iter().enumerate() {
            tx.execute(
                "INSERT INTO mock_item (session_id, position, card_id) VALUES (?1, ?2, ?3)",
                params![id, i64::try_from(pos).expect("few items"), card],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// Records a self-score for a card of an open session and, in the same transaction, the
    /// same number as an FSRS rating (owner decision 7, `docs/INTERVIEW_RESEARCH.md` §4).
    /// `in_store` = the card is still loaded; checked after session membership so a card that
    /// was never in the session is refused as such.
    #[allow(clippy::too_many_arguments)]
    pub fn record_mock_answer(
        &mut self,
        session_id: i64,
        card_id: &str,
        in_store: bool,
        rating: Rating,
        elapsed_sec: i64,
        now: DateTime<Utc>,
        schedule: impl FnOnce(Option<&CardState>) -> CardState,
    ) -> MockWrite<CardState> {
        self.record_mock_answer_with_ai(
            session_id,
            card_id,
            in_store,
            rating,
            elapsed_sec,
            None,
            now,
            schedule,
        )
    }

    /// [`Db::record_mock_answer`] that also copies the readiness score of a graded AI session
    /// for the same card (and, if the AI session is tied to one, the same mock session).
    #[allow(clippy::too_many_arguments)]
    pub fn record_mock_answer_with_ai(
        &mut self,
        session_id: i64,
        card_id: &str,
        in_store: bool,
        rating: Rating,
        elapsed_sec: i64,
        ai_session: Option<i64>,
        now: DateTime<Utc>,
        schedule: impl FnOnce(Option<&CardState>) -> CardState,
    ) -> MockWrite<CardState> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let Some(session) = read_mock_session(&tx, session_id)? else {
            return Ok(Err(MockRefusal::NoSession));
        };
        if session.finished_at.is_some() {
            return Ok(Err(MockRefusal::Finished));
        }
        if !session.card_ids.iter().any(|c| c == card_id) {
            return Ok(Err(MockRefusal::NotInSession));
        }
        if !in_store {
            return Ok(Err(MockRefusal::CardGone));
        }
        let answered: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM mock_answer WHERE session_id = ?1 AND card_id = ?2",
                params![session_id, card_id],
                |r| r.get(0),
            )
            .optional()?;
        if answered.is_some() {
            return Ok(Err(MockRefusal::AlreadyAnswered));
        }
        let ai_score: Option<i64> = match ai_session {
            None => None,
            Some(ai) => {
                let found: Option<(String, Option<i64>, i64)> = tx
                    .query_row(
                        "SELECT s.card_id, s.mock_session_id, c.readiness_score
                         FROM ai_session s JOIN ai_score c ON c.session_id = s.id
                         WHERE s.id = ?1",
                        params![ai],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                    .optional()?;
                match found {
                    Some((card, mock, score))
                        if card == card_id && mock.is_none_or(|m| m == session_id) =>
                    {
                        Some(score)
                    }
                    _ => return Ok(Err(MockRefusal::AiSessionMismatch)),
                }
            }
        };
        tx.execute(
            "INSERT INTO mock_answer (session_id, card_id, self_score, elapsed_sec, answered_at, ai_score)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![session_id, card_id, rating.number(), elapsed_sec, ms(now), ai_score],
        )?;
        let prev = read_state(&tx, card_id)?;
        finish(tx, card_id, rating, now, prev.as_ref(), schedule).map(Ok)
    }

    /// Closes an open session that has at least one answer; returns the session as it was read
    /// in the transaction and its answers.
    pub fn finish_mock_session(
        &mut self,
        session_id: i64,
        now: DateTime<Utc>,
    ) -> MockWrite<(MockSessionRow, Vec<MockAnswerRow>)> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let Some(session) = read_mock_session(&tx, session_id)? else {
            return Ok(Err(MockRefusal::NoSession));
        };
        if session.finished_at.is_some() {
            return Ok(Err(MockRefusal::Finished));
        }
        let answers = read_mock_answers(
            &tx,
            "WHERE session_id = ?1 ORDER BY answered_at, rowid",
            params![session_id],
        )?;
        if answers.is_empty() {
            return Ok(Err(MockRefusal::NothingAnswered));
        }
        tx.execute(
            "UPDATE mock_session SET finished_at = ?2 WHERE id = ?1",
            params![session_id, ms(now)],
        )?;
        tx.commit()?;
        Ok(Ok((session, answers)))
    }

    /// Every mock answer, oldest first. `rowid` (insert order; rows are never deleted) breaks
    /// ties within a millisecond, so the last write is always the latest score.
    pub fn mock_answers(&self) -> Result<Vec<MockAnswerRow>, DbError> {
        read_mock_answers(&self.conn, "ORDER BY answered_at, rowid", [])
    }

    /// `(domain, finished_at)` of every finished session. `ai_scored`: only sessions with at
    /// least one AI-scored answer (the AI readiness basis: a self-only mock does not refresh it).
    pub fn finished_mock_sessions(
        &self,
        ai_scored: bool,
    ) -> Result<Vec<(String, DateTime<Utc>)>, DbError> {
        let mut stmt = self.conn.prepare_cached(if ai_scored {
            "SELECT domain, finished_at FROM mock_session s WHERE finished_at IS NOT NULL
             AND EXISTS (SELECT 1 FROM mock_answer a WHERE a.session_id = s.id AND a.ai_score IS NOT NULL)"
        } else {
            "SELECT domain, finished_at FROM mock_session WHERE finished_at IS NOT NULL"
        })?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        rows.map(|r| {
            let (d, at) = r?;
            Ok((d, from_ms("mock_session", at)?))
        })
        .collect()
    }
}

fn read_mock_session(conn: &Connection, id: i64) -> Result<Option<MockSessionRow>, DbError> {
    let raw = conn
        .prepare_cached(
            "SELECT domain, seed, time_limit_sec, started_at, finished_at
             FROM mock_session WHERE id = ?1",
        )?
        .query_row(params![id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, Option<i64>>(4)?,
            ))
        })
        .optional()?;
    let Some((domain, seed, time_limit_sec, started, finished)) = raw else {
        return Ok(None);
    };
    let mut stmt = conn
        .prepare_cached("SELECT card_id FROM mock_item WHERE session_id = ?1 ORDER BY position")?;
    let card_ids = stmt
        .query_map(params![id], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(MockSessionRow {
        id,
        domain,
        seed,
        time_limit_sec,
        started_at: from_ms("mock_session", started)?,
        finished_at: finished.map(|f| from_ms("mock_session", f)).transpose()?,
        card_ids,
    }))
}

fn read_mock_answers(
    conn: &Connection,
    tail: &'static str,
    p: impl rusqlite::Params,
) -> Result<Vec<MockAnswerRow>, DbError> {
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT session_id, card_id, self_score, elapsed_sec, answered_at, ai_score FROM mock_answer {tail}"
    ))?;
    let rows = stmt.query_map(p, |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, i64>(3)?,
            r.get::<_, i64>(4)?,
            r.get::<_, Option<i64>>(5)?,
        ))
    })?;
    rows.map(|r| {
        let (session_id, card_id, score, elapsed_sec, at, ai) = r?;
        Ok(MockAnswerRow {
            session_id,
            card_id,
            self_score: u8::try_from(score)
                .ok()
                .filter(|s| (1..=4).contains(s))
                .ok_or_else(|| DbError::Corrupt {
                    table: "mock_answer",
                    detail: format!("self_score {score}"),
                })?,
            elapsed_sec,
            answered_at: from_ms("mock_answer", at)?,
            ai_score: ai
                .map(|v| {
                    u8::try_from(v)
                        .ok()
                        .filter(|s| (1..=4).contains(s))
                        .ok_or_else(|| DbError::Corrupt {
                            table: "mock_answer",
                            detail: format!("ai_score {v}"),
                        })
                })
                .transpose()?,
        })
    })
    .collect()
}

fn read_state(conn: &Connection, card_id: &str) -> Result<Option<CardState>, DbError> {
    let raw = conn
        .prepare_cached(
            "SELECT state, due, stability, difficulty, elapsed_days, scheduled_days, reps, lapses,
                    last_review
             FROM review_card WHERE card_id = ?1",
        )?
        .query_row(params![card_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, f64>(2)?,
                r.get::<_, f64>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
                r.get::<_, i64>(7)?,
                r.get::<_, i64>(8)?,
            ))
        })
        .optional()?;
    raw.map(|(s, due, stab, diff, el, sch, reps, lapses, last)| {
        Ok(CardState {
            state: state("review_card", s)?,
            due: from_ms("review_card", due)?,
            stability: stab,
            difficulty: diff,
            elapsed_days: el,
            scheduled_days: sch,
            reps,
            lapses,
            last_review: from_ms("review_card", last)?,
        })
    })
    .transpose()
}

fn finish(
    tx: rusqlite::Transaction<'_>,
    card_id: &str,
    rating: Rating,
    now: DateTime<Utc>,
    prev: Option<&CardState>,
    schedule: impl FnOnce(Option<&CardState>) -> CardState,
) -> Result<CardState, DbError> {
    let before = prev.map_or(State::New, |p| p.state);
    let next = schedule(prev);
    tx.execute(
        "INSERT INTO review_card (card_id, state, due, stability, difficulty, elapsed_days,
                                  scheduled_days, reps, lapses, last_review)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT (card_id) DO UPDATE SET
           state = excluded.state, due = excluded.due, stability = excluded.stability,
           difficulty = excluded.difficulty, elapsed_days = excluded.elapsed_days,
           scheduled_days = excluded.scheduled_days, reps = excluded.reps,
           lapses = excluded.lapses, last_review = excluded.last_review",
        params![
            card_id,
            next.state.number(),
            ms(next.due),
            next.stability,
            next.difficulty,
            next.elapsed_days,
            next.scheduled_days,
            next.reps,
            next.lapses,
            ms(next.last_review),
        ],
    )?;
    tx.execute(
        "INSERT INTO review_log (card_id, rating, state_before, state_after, elapsed_days,
                                 scheduled_days, stability, difficulty, due, reviewed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            card_id,
            rating.number(),
            before.number(),
            next.state.number(),
            next.elapsed_days,
            next.scheduled_days,
            next.stability,
            next.difficulty,
            ms(next.due),
            ms(now),
        ],
    )?;
    tx.commit()?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::Scheduler;
    use chrono::TimeZone;

    #[test]
    fn a_failed_fsrs_write_rolls_the_mock_answer_back() {
        let mut db = Db::open_in_memory().unwrap();
        let now = Utc.with_ymd_and_hms(2026, 12, 31, 3, 0, 0).unwrap();
        let s = db.create_mock_session("sd", 1, None, now, &["c1"]).unwrap();
        // The FSRS step fails after the mock_answer insert: nothing may stay.
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            db.record_mock_answer(s, "c1", true, Rating::Good, 60, now, |_| {
                panic!("scheduler failed")
            })
        }));
        assert!(failed.is_err());
        assert!(db.mock_answers().unwrap().is_empty());
        assert!(db.card_state("c1").unwrap().is_none());
        // …and the same answer can be retried.
        let sched = Scheduler::new();
        let next = db
            .record_mock_answer(s, "c1", true, Rating::Good, 60, now, |p| {
                sched.review(p, Rating::Good, now)
            })
            .unwrap()
            .unwrap();
        assert_eq!(db.card_state("c1").unwrap().unwrap().due, next.due);
        assert_eq!(db.mock_answers().unwrap().len(), 1);
    }

    #[test]
    fn same_millisecond_answers_keep_insert_order() {
        let mut db = Db::open_in_memory().unwrap();
        let now = Utc.with_ymd_and_hms(2026, 12, 31, 3, 0, 0).unwrap();
        let s1 = db.create_mock_session("sd", 1, None, now, &["c1"]).unwrap();
        let s2 = db.create_mock_session("sd", 2, None, now, &["c1"]).unwrap();
        let sched = Scheduler::new();
        for (s, r) in [(s2, Rating::Again), (s1, Rating::Easy)] {
            db.record_mock_answer(s, "c1", true, r, 1, now, |p| sched.review(p, r, now))
                .unwrap()
                .unwrap();
        }
        let a = db.mock_answers().unwrap();
        assert_eq!(a.last().unwrap().self_score, 4, "the later write wins");
    }

    #[test]
    fn mock_refusals_come_in_the_documented_order() {
        let mut db = Db::open_in_memory().unwrap();
        let now = Utc.with_ymd_and_hms(2026, 12, 31, 3, 0, 0).unwrap();
        let s = db.create_mock_session("sd", 1, None, now, &["c1"]).unwrap();
        let sched = Scheduler::new();
        let rec = |db: &mut Db, s: i64, card: &str, in_store: bool| {
            db.record_mock_answer(s, card, in_store, Rating::Good, 1, now, |p| {
                sched.review(p, Rating::Good, now)
            })
            .unwrap()
            .map(|_| ())
        };
        assert_eq!(rec(&mut db, 99, "c1", true), Err(MockRefusal::NoSession));
        // Never in the session wins over not in the store.
        assert_eq!(rec(&mut db, s, "zz", false), Err(MockRefusal::NotInSession));
        assert_eq!(rec(&mut db, s, "c1", false), Err(MockRefusal::CardGone));
        assert_eq!(
            db.finish_mock_session(s, now).unwrap().map(|_| ()),
            Err(MockRefusal::NothingAnswered)
        );
        assert_eq!(rec(&mut db, s, "c1", true), Ok(()));
        assert_eq!(
            rec(&mut db, s, "c1", true),
            Err(MockRefusal::AlreadyAnswered)
        );
        let (row, answers) = db.finish_mock_session(s, now).unwrap().unwrap();
        assert_eq!((row.domain.as_str(), answers.len()), ("sd", 1));
        assert_eq!(rec(&mut db, s, "c1", true), Err(MockRefusal::Finished));
    }
}
