//! FSRS scheduling. The algorithm is `rs-fsrs` (open-spaced-repetition, FSRS-5 with the
//! default 19 weights); this module only maps between its types and ours and fixes the
//! parameters: retention 0.9, maximum interval 36500 days, short-term steps on, fuzz off.
//!
//! Tests below check the wrapper against the reference interval sequence that `rs-fsrs` and
//! `ts-fsrs` share, and against the FSRS-5 formulas written out independently
//! (<https://github.com/open-spaced-repetition/fsrs4anki/wiki/The-Algorithm>).

use chrono::{DateTime, Utc};
use serde::Serialize;

/// Again / Hard / Good / Easy (CONTRACT §4 `rating: 1 | 2 | 3 | 4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl Rating {
    #[must_use]
    pub fn from_number(n: i64) -> Option<Self> {
        match n {
            1 => Some(Self::Again),
            2 => Some(Self::Hard),
            3 => Some(Self::Good),
            4 => Some(Self::Easy),
            _ => None,
        }
    }

    #[must_use]
    pub fn number(self) -> u8 {
        self as u8
    }

    fn to_fsrs(self) -> rs_fsrs::Rating {
        match self {
            Self::Again => rs_fsrs::Rating::Again,
            Self::Hard => rs_fsrs::Rating::Hard,
            Self::Good => rs_fsrs::Rating::Good,
            Self::Easy => rs_fsrs::Rating::Easy,
        }
    }
}

/// FSRS card state. Stored as 0..=3 in `review_card.state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    New = 0,
    Learning = 1,
    Review = 2,
    Relearning = 3,
}

impl State {
    #[must_use]
    pub fn from_number(n: i64) -> Option<Self> {
        match n {
            0 => Some(Self::New),
            1 => Some(Self::Learning),
            2 => Some(Self::Review),
            3 => Some(Self::Relearning),
            _ => None,
        }
    }

    #[must_use]
    pub fn number(self) -> i64 {
        self as i64
    }

    fn to_fsrs(self) -> rs_fsrs::State {
        match self {
            Self::New => rs_fsrs::State::New,
            Self::Learning => rs_fsrs::State::Learning,
            Self::Review => rs_fsrs::State::Review,
            Self::Relearning => rs_fsrs::State::Relearning,
        }
    }

    fn from_fsrs(s: rs_fsrs::State) -> Self {
        match s {
            rs_fsrs::State::New => Self::New,
            rs_fsrs::State::Learning => Self::Learning,
            rs_fsrs::State::Review => Self::Review,
            rs_fsrs::State::Relearning => Self::Relearning,
        }
    }
}

/// One card's scheduling state (`review_card` row without the id).
#[derive(Debug, Clone, PartialEq)]
pub struct CardState {
    pub state: State,
    pub due: DateTime<Utc>,
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: i64,
    pub scheduled_days: i64,
    pub reps: i64,
    pub lapses: i64,
    pub last_review: DateTime<Utc>,
}

/// FSRS with this app's fixed parameters.
#[derive(Debug, Clone)]
pub struct Scheduler {
    fsrs: rs_fsrs::FSRS,
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    #[must_use]
    pub fn new() -> Self {
        let params = rs_fsrs::Parameters {
            request_retention: 0.9,
            maximum_interval: 36500,
            enable_short_term: true,
            // Same input → same schedule. Fuzz only spreads siblings apart; with one user
            // and few cards determinism is worth more (and keeps tests exact).
            enable_fuzz: false,
            ..rs_fsrs::Parameters::default()
        };
        Self {
            fsrs: rs_fsrs::FSRS::new(params),
        }
    }

    /// The state after rating a card at `now`. `prev = None` is a card never reviewed.
    #[must_use]
    pub fn review(
        &self,
        prev: Option<&CardState>,
        rating: Rating,
        now: DateTime<Utc>,
    ) -> CardState {
        let card = prev.map_or_else(
            || rs_fsrs::Card {
                due: now,
                last_review: now,
                ..rs_fsrs::Card::default()
            },
            |p| rs_fsrs::Card {
                due: p.due,
                stability: p.stability,
                difficulty: p.difficulty,
                elapsed_days: p.elapsed_days,
                scheduled_days: p.scheduled_days,
                reps: i32::try_from(p.reps).unwrap_or(i32::MAX),
                lapses: i32::try_from(p.lapses).unwrap_or(i32::MAX),
                state: p.state.to_fsrs(),
                last_review: p.last_review,
            },
        );
        let next = self.fsrs.next(card, now, rating.to_fsrs()).card;
        CardState {
            state: State::from_fsrs(next.state),
            due: next.due,
            stability: next.stability,
            difficulty: next.difficulty,
            elapsed_days: next.elapsed_days,
            scheduled_days: next.scheduled_days,
            reps: i64::from(next.reps),
            lapses: i64::from(next.lapses),
            last_review: next.last_review,
        }
    }
}

#[cfg(test)]
// Single letters follow the spec's notation (S, D, R, G, w).
#[allow(
    clippy::many_single_char_names,
    clippy::float_cmp,
    clippy::single_match_else,
    clippy::match_same_arms
)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    /// FSRS-5 default weights (same as `rs_fsrs::Parameters::default().w`).
    const W: [f64; 19] = [
        0.4072, 1.1829, 3.1262, 15.4722, 7.2102, 0.5316, 1.0651, 0.0234, 1.616, 0.1544, 1.0824,
        1.9813, 0.0953, 0.2975, 2.2042, 0.2407, 2.9466, 0.5034, 0.6567,
    ];
    const DECAY: f64 = -0.5;
    const FACTOR: f64 = 19.0 / 81.0;

    // ---- FSRS-5 formulas, written from the spec, not from rs-fsrs ----
    fn d0(g: f64) -> f64 {
        (W[4] - (W[5] * (g - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
    }
    fn s0(g: usize) -> f64 {
        W[g - 1]
    }
    fn retrievability(t_days: f64, s: f64) -> f64 {
        (1.0 + FACTOR * t_days / s).powf(DECAY)
    }
    fn interval(s: f64) -> i64 {
        // r = 0.9 makes the bracket exactly FACTOR, so I = S (then rounded, at least 1 day).
        let i = s / FACTOR * (0.9f64.powf(1.0 / DECAY) - 1.0);
        #[allow(clippy::cast_possible_truncation)]
        let i = i.round().clamp(1.0, 36500.0) as i64;
        i
    }
    fn next_d(d: f64, g: f64) -> f64 {
        (W[7] * d0(4.0) + (1.0 - W[7]) * (d - W[6] * (g - 3.0))).clamp(1.0, 10.0)
    }
    fn short_term_s(s: f64, g: f64) -> f64 {
        s * (W[17] * (g - 3.0 + W[18])).exp()
    }
    fn recall_s(d: f64, s: f64, r: f64, g: Rating) -> f64 {
        let m = match g {
            Rating::Hard => W[15],
            Rating::Easy => W[16],
            _ => 1.0,
        };
        s * (W[8].exp() * (11.0 - d) * s.powf(-W[9]) * ((W[10] * (1.0 - r)).exp() - 1.0) * m + 1.0)
    }
    fn forget_s(d: f64, s: f64, r: f64) -> f64 {
        W[11] * d.powf(-W[12]) * ((s + 1.0).powf(W[13]) - 1.0) * (W[14] * (1.0 - r)).exp()
    }

    fn t0() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2022, 11, 29, 12, 30, 0).unwrap()
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn weights_are_the_fsrs5_defaults() {
        assert_eq!(rs_fsrs::Parameters::default().w, W);
    }

    /// Reference sequence of `rs-fsrs`/`ts-fsrs` (FSRS-5 defaults, short-term on, no fuzz):
    /// each review happens exactly at the previous due time.
    #[test]
    fn reference_interval_sequence() {
        use Rating::{Again, Good};
        let ratings = [
            Good, Good, Good, Good, Good, Good, Again, Again, Good, Good, Good, Good, Good,
        ];
        let s = Scheduler::new();
        let (mut card, mut now) = (None::<CardState>, t0());
        let mut intervals = vec![];
        for r in ratings {
            let next = s.review(card.as_ref(), r, now);
            intervals.push(next.scheduled_days);
            now = next.due;
            card = Some(next);
        }
        assert_eq!(intervals, [0, 4, 15, 48, 136, 351, 0, 0, 7, 13, 24, 43, 77]);
    }

    #[test]
    fn new_card_follows_initial_stability_and_difficulty() {
        let s = Scheduler::new();
        let now = t0();
        for (r, g, step_min) in [
            (Rating::Again, 1, Some(1)),
            (Rating::Hard, 2, Some(5)),
            (Rating::Good, 3, Some(10)),
            (Rating::Easy, 4, None),
        ] {
            let c = s.review(None, r, now);
            assert!(close(c.stability, s0(g)), "{r:?} S");
            #[allow(clippy::cast_precision_loss)]
            let gf = g as f64;
            assert!(close(c.difficulty, d0(gf)), "{r:?} D");
            assert_eq!(c.reps, 1);
            assert_eq!(c.last_review, now);
            match step_min {
                Some(m) => {
                    assert_eq!(c.state, State::Learning);
                    assert_eq!(c.scheduled_days, 0);
                    assert_eq!(c.due, now + Duration::minutes(m));
                }
                None => {
                    // Easy skips learning: I(S0(4)) = round(15.4722) = 15 days.
                    assert_eq!(c.state, State::Review);
                    assert_eq!(c.scheduled_days, interval(s0(4)));
                    assert_eq!(c.scheduled_days, 15);
                    assert_eq!(c.due, now + Duration::days(15));
                }
            }
        }
    }

    #[test]
    fn learning_good_uses_short_term_stability() {
        let s = Scheduler::new();
        let first = s.review(None, Rating::Good, t0());
        let at = first.due;
        let second = s.review(Some(&first), Rating::Good, at);
        let expect_s = short_term_s(s0(3), 3.0);
        assert!(close(second.stability, expect_s));
        assert!(close(second.difficulty, next_d(d0(3.0), 3.0)));
        assert_eq!(second.state, State::Review);
        assert_eq!(second.scheduled_days, interval(expect_s));
        assert_eq!(second.due, at + Duration::days(interval(expect_s)));
    }

    #[test]
    fn review_success_and_lapse_follow_the_formulas() {
        let s = Scheduler::new();
        let a = s.review(None, Rating::Easy, t0()); // review, S = w3, due +15d
        // Review 3 days late: elapsed = 18 days.
        let at = a.due + Duration::days(3);
        let r = retrievability(18.0, a.stability);

        let good = s.review(Some(&a), Rating::Good, at);
        assert!(close(
            good.stability,
            recall_s(a.difficulty, a.stability, r, Rating::Good)
        ));
        assert!(close(good.difficulty, next_d(a.difficulty, 3.0)));
        assert_eq!(good.state, State::Review);
        assert_eq!(good.elapsed_days, 18);
        assert_eq!(good.lapses, 0);
        assert_eq!(good.due, at + Duration::days(good.scheduled_days));
        assert!(good.scheduled_days >= interval(good.stability));

        let again = s.review(Some(&a), Rating::Again, at);
        assert!(close(
            again.stability,
            forget_s(a.difficulty, a.stability, r)
        ));
        assert!(close(again.difficulty, next_d(a.difficulty, 1.0)));
        assert_eq!(again.state, State::Relearning);
        assert_eq!(again.lapses, 1);
        assert_eq!(again.scheduled_days, 0);
        assert_eq!(again.due, at + Duration::minutes(5));
    }

    #[test]
    fn hard_good_easy_intervals_are_ordered() {
        let s = Scheduler::new();
        let a = s.review(None, Rating::Easy, t0());
        let at = a.due;
        let [h, g, e] = [Rating::Hard, Rating::Good, Rating::Easy]
            .map(|r| s.review(Some(&a), r, at).scheduled_days);
        assert!(h < g && g < e, "{h} {g} {e}");
    }

    /// PLAN M3: rating 10 cards moves every card's `due` by the FSRS rule for its rating.
    #[test]
    fn ten_cards_get_due_updated_by_fsrs_rules() {
        let s = Scheduler::new();
        let now = t0();
        let ratings = [
            Rating::Again,
            Rating::Hard,
            Rating::Good,
            Rating::Easy,
            Rating::Good,
            Rating::Again,
            Rating::Easy,
            Rating::Hard,
            Rating::Good,
            Rating::Easy,
        ];
        for (i, r) in ratings.into_iter().enumerate() {
            // Half the cards are new, half already in review (first rated Easy 20 days ago).
            let prev = (i % 2 == 1).then(|| s.review(None, Rating::Easy, now - Duration::days(20)));
            let next = s.review(prev.as_ref(), r, now);
            assert!(next.due > now, "card {i}");
            assert_eq!(next.last_review, now);
            let expected_due = match (prev.is_some(), r) {
                (false, Rating::Again) => now + Duration::minutes(1),
                (false, Rating::Hard) => now + Duration::minutes(5),
                (false, Rating::Good) => now + Duration::minutes(10),
                (true, Rating::Again) => now + Duration::minutes(5),
                _ => now + Duration::days(next.scheduled_days),
            };
            assert_eq!(next.due, expected_due, "card {i} {r:?}");
            if let Some(p) = prev {
                let r_now = retrievability(20.0, p.stability);
                let expect_s = if r == Rating::Again {
                    forget_s(p.difficulty, p.stability, r_now)
                } else {
                    recall_s(p.difficulty, p.stability, r_now, r)
                };
                assert!(close(next.stability, expect_s), "card {i}");
            }
        }
    }

    #[test]
    fn same_input_same_schedule() {
        let s = Scheduler::new();
        let a = s.review(None, Rating::Easy, t0());
        let at = a.due + Duration::days(40);
        assert_eq!(
            s.review(Some(&a), Rating::Good, at),
            s.review(Some(&a), Rating::Good, at)
        );
    }
}
