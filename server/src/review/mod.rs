//! Single-user FSRS review (`docs/API.md` §4): scheduler, `SQLite` state, and the rules for
//! "today", the due queue and the daily new-card limit.

pub mod ai_db;
pub mod db;
pub mod fsrs;
pub mod http;
pub mod present_db;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{DateTime, Duration, FixedOffset, NaiveDate, Utc};

use crate::config::ApiToken;
use crate::content::model::Card;
pub use db::{Db, DbError, LogRow, MockAnswerRow, MockRefusal, MockSessionRow};
pub use fsrs::{CardState, Rating, Scheduler, State};

/// Source of "now". Tests pass a controllable clock.
pub type Clock = Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>;

/// Everything the review routes need. Shared by all requests; the DB connection is behind a
/// mutex (single instance, single connection: docs/API.md §4.1).
pub struct Review {
    db: Mutex<Db>,
    scheduler: Scheduler,
    pub new_cards_per_day: u32,
    pub utc_offset: FixedOffset,
    pub api_token: Option<ApiToken>,
    clock: Clock,
}

impl std::fmt::Debug for Review {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Review")
            .field("new_cards_per_day", &self.new_cards_per_day)
            .field("utc_offset", &self.utc_offset)
            .field("api_token", &self.api_token)
            .finish_non_exhaustive()
    }
}

impl Review {
    #[must_use]
    pub fn new(
        db: Db,
        new_cards_per_day: u32,
        utc_offset: FixedOffset,
        api_token: Option<ApiToken>,
        clock: Clock,
    ) -> Self {
        Self {
            db: Mutex::new(db),
            scheduler: Scheduler::new(),
            new_cards_per_day,
            utc_offset,
            api_token,
            clock,
        }
    }

    #[must_use]
    pub fn now(&self) -> DateTime<Utc> {
        (self.clock)()
    }

    #[must_use]
    pub fn scheduler(&self) -> &Scheduler {
        &self.scheduler
    }

    /// The DB. A panic while holding the lock cannot leave a half-written row (every write
    /// is one transaction), so a poisoned lock is safe to reuse.
    pub fn db(&self) -> MutexGuard<'_, Db> {
        self.db
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[must_use]
    pub fn day(&self, now: DateTime<Utc>) -> Day {
        Day::containing(now, self.utc_offset)
    }
}

/// One local calendar day in UTC bounds `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day {
    pub date: NaiveDate,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl Day {
    /// # Panics
    ///
    /// Never: midnight exists and a fixed offset has no gaps.
    #[must_use]
    pub fn containing(now: DateTime<Utc>, offset: FixedOffset) -> Self {
        let date = now.with_timezone(&offset).date_naive();
        let start = date
            .and_hms_opt(0, 0, 0)
            .expect("midnight exists")
            .and_local_timezone(offset)
            .single()
            .expect("a fixed offset has no gaps")
            .with_timezone(&Utc);
        Self {
            date,
            start,
            end: start + Duration::days(1),
        }
    }
}

/// Is a card in this state due for the queue right now? Review cards count by day (due
/// any time today); learning steps (minutes) only once their time has come.
#[must_use]
pub fn is_due(state: State, due: DateTime<Utc>, now: DateTime<Utc>, day: &Day) -> bool {
    match state {
        State::Review => due < day.end,
        State::Learning | State::Relearning => due <= now,
        // A stored row is never `New` (rating moves it on), but treat it like a new card.
        State::New => false,
    }
}

/// A learning step that comes back later today.
#[must_use]
pub fn is_later_today(state: State, due: DateTime<Utc>, now: DateTime<Utc>, day: &Day) -> bool {
    matches!(state, State::Learning | State::Relearning) && due > now && due < day.end
}

/// One queue entry before it is turned into JSON.
#[derive(Debug, Clone)]
pub struct QueueEntry<'a> {
    pub card: &'a Card,
    pub state: State,
    pub due: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct QueuePlan<'a> {
    /// Due cards (by due, then id) followed by today's new cards (by id).
    pub entries: Vec<QueueEntry<'a>>,
    pub due_count: usize,
    pub new_count: usize,
    pub later_today: usize,
}

/// Builds today's queue from the cards that pass the request's filters (in id order) and
/// the stored states. `new_left` = how many new cards may still be introduced today.
#[must_use]
#[allow(clippy::implicit_hasher)]
pub fn plan_queue<'a>(
    cards: impl Iterator<Item = &'a Card>,
    states: &HashMap<String, (State, DateTime<Utc>)>,
    now: DateTime<Utc>,
    day: &Day,
    new_left: usize,
) -> QueuePlan<'a> {
    let mut due = Vec::new();
    let mut new = Vec::new();
    let mut later_today = 0;
    for card in cards {
        match states.get(&card.id) {
            None => new.push(QueueEntry {
                card,
                state: State::New,
                due: None,
            }),
            Some(&(state, at)) if is_due(state, at, now, day) => due.push(QueueEntry {
                card,
                state,
                due: Some(at),
            }),
            Some(&(state, at)) => {
                if is_later_today(state, at, now, day) {
                    later_today += 1;
                }
            }
        }
    }
    due.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| a.card.id.cmp(&b.card.id)));
    new.truncate(new_left);
    let (due_count, new_count) = (due.len(), new.len());
    due.extend(new);
    QueuePlan {
        entries: due,
        due_count,
        new_count,
        later_today,
    }
}

/// New cards introduced (first rated) in `logs`.
#[must_use]
pub fn new_introduced(logs: &[LogRow]) -> usize {
    logs.iter().filter(|l| l.state_before == State::New).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn kst() -> FixedOffset {
        FixedOffset::east_opt(9 * 3600).unwrap()
    }

    #[test]
    fn day_bounds_follow_the_offset() {
        // 2026-12-01 23:30 UTC is 2026-12-02 08:30 in +09:00.
        let now = Utc.with_ymd_and_hms(2026, 12, 1, 23, 30, 0).unwrap();
        let d = Day::containing(now, kst());
        assert_eq!(d.date, NaiveDate::from_ymd_opt(2026, 12, 2).unwrap());
        assert_eq!(
            d.start,
            Utc.with_ymd_and_hms(2026, 12, 1, 15, 0, 0).unwrap()
        );
        assert_eq!(d.end, Utc.with_ymd_and_hms(2026, 12, 2, 15, 0, 0).unwrap());
        let utc = Day::containing(now, FixedOffset::east_opt(0).unwrap());
        assert_eq!(utc.date, NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
    }

    #[test]
    fn review_cards_are_due_by_day_learning_steps_by_minute() {
        let now = Utc.with_ymd_and_hms(2026, 12, 1, 3, 0, 0).unwrap(); // 12:00 KST
        let day = Day::containing(now, kst());
        let tonight = now + Duration::hours(10); // 22:00 KST, still today
        let tomorrow = now + Duration::hours(13); // 01:00 KST next day
        assert!(is_due(State::Review, tonight, now, &day));
        assert!(!is_due(State::Review, tomorrow, now, &day));
        assert!(!is_due(
            State::Learning,
            now + Duration::minutes(10),
            now,
            &day
        ));
        assert!(is_due(State::Relearning, now, now, &day));
        assert!(is_later_today(
            State::Learning,
            now + Duration::minutes(10),
            now,
            &day
        ));
        assert!(!is_later_today(State::Review, tonight, now, &day));
    }
}
