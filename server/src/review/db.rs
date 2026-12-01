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
    conn: Connection,
}

impl std::fmt::Debug for Db {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Db").finish_non_exhaustive()
    }
}

fn ms(t: DateTime<Utc>) -> i64 {
    t.timestamp_millis()
}

fn from_ms(table: &'static str, v: i64) -> Result<DateTime<Utc>, DbError> {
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
