//! Mock interview (`docs/API.md` §6): which cards a session asks, and the readiness report.
//! Both are pure functions over the loaded cards and the stored answers; the routes are in
//! [`http`], the tables in [`crate::review::db`].

pub mod http;

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use crate::content::model::{Card, CardType, InterviewScope};
use crate::review::MockAnswerRow;

/// A domain counts only after this many distinct cards have a mock score (owner decision 6).
pub const MIN_CARDS: usize = 10;
/// Ready = latest-score average at least this (inclusive).
pub const THRESHOLD: u8 = 3;
/// …and a finished session in the domain within this many days (`now − 14×24h`, inclusive).
pub const WINDOW_DAYS: i64 = 14;
/// At most this many cards of one scope topic in a session.
pub const PER_TOPIC: usize = 2;

/// Suggested seconds per item: concept 3 min, open 8 min, design case 35 min
/// (`docs/INTERVIEW_RESEARCH.md` §3.3).
#[must_use]
pub fn suggested_sec(card: &Card) -> u32 {
    let design = card
        .interview
        .as_ref()
        .is_some_and(|i| i.template.as_deref() == Some("design"));
    match card.card_type {
        CardType::Open if design => 35 * 60,
        CardType::Open => 8 * 60,
        _ => 3 * 60,
    }
}

/// The latest mock score of a card and when it was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Last {
    pub score: u8,
    pub at: DateTime<Utc>,
}

/// Which number a mock answer counts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ScoreBasis {
    /// The owner's self-score (F5).
    #[default]
    #[serde(rename = "self")]
    SelfScore,
    /// The AI interviewer's score. Only answers that have one count: past self-scores do not
    /// (`docs/AI_INTERVIEWER.md` decision 1). On only when the local model passed the grader
    /// eval (decision 11, `STUDY_AI_READINESS`).
    Ai,
}

/// Latest score per card. `answers` must be oldest first, so a later answer replaces an
/// earlier one.
#[must_use]
pub fn latest(answers: &[MockAnswerRow]) -> HashMap<&str, Last> {
    latest_by(answers, ScoreBasis::SelfScore)
}

/// [`latest`] on the given basis.
#[must_use]
pub fn latest_by(answers: &[MockAnswerRow], basis: ScoreBasis) -> HashMap<&str, Last> {
    let mut out = HashMap::new();
    for a in answers {
        let score = match basis {
            ScoreBasis::SelfScore => Some(a.self_score),
            ScoreBasis::Ai => a.ai_score,
        };
        if let Some(score) = score {
            out.insert(
                a.card_id.as_str(),
                Last {
                    score,
                    at: a.answered_at,
                },
            );
        }
    }
    out
}

/// The cards a mock session may ask in `domain`: interview cards whose first scope ref is in
/// that domain. Hidden cards never reach the store; mcq never carries `scopeRefs` (schema).
pub fn pool<'a>(cards: &'a [Card], domain: &str) -> impl Iterator<Item = &'a Card> {
    cards.iter().filter(move |c| {
        c.card_type != CardType::Mcq && c.interview.as_ref().is_some_and(|i| i.domain == domain)
    })
}

/// Order of score tiers: weakest first, then unseen, then the strong ones.
fn tier(last: Option<&Last>) -> u8 {
    match last.map(|l| l.score) {
        Some(1) => 0,
        Some(2) => 1,
        None => 2,
        Some(3) => 3,
        Some(_) => 4,
    }
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn fnv1a64(s: &str) -> u64 {
    s.bytes().fold(0xCBF2_9CE4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// Seeded tie-break: same seed, same order; no RNG crate, no global state.
fn shuffle_key(seed: u64, id: &str) -> u64 {
    splitmix64(seed ^ fnv1a64(id))
}

/// A session seed from the clock.
#[must_use]
pub fn seed_from(now: DateTime<Utc>) -> i64 {
    // Bit-for-bit: SQLite stores i64, the mix works on u64.
    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    let s = splitmix64(now.timestamp_millis() as u64) as i64;
    s
}

/// Picks up to `count` cards: by tier (latest score 1 → 2 → unseen → 3 → 4), then the
/// longest-unseen first, then a seeded shuffle; at most [`PER_TOPIC`] per scope topic.
#[must_use]
#[allow(clippy::implicit_hasher)]
pub fn plan<'a>(
    pool: impl Iterator<Item = &'a Card>,
    last: &HashMap<&str, Last>,
    seed: i64,
    count: usize,
) -> Vec<&'a Card> {
    #[allow(clippy::cast_sign_loss)]
    let seed = seed as u64;
    let mut cards: Vec<(&Card, Option<&Last>)> =
        pool.map(|c| (c, last.get(c.id.as_str()))).collect();
    cards.sort_by(|(a, la), (b, lb)| {
        tier(*la)
            .cmp(&tier(*lb))
            .then_with(|| la.map(|l| l.at).cmp(&lb.map(|l| l.at)))
            .then_with(|| shuffle_key(seed, &a.id).cmp(&shuffle_key(seed, &b.id)))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut per_topic: HashMap<&str, usize> = HashMap::new();
    let mut out = Vec::with_capacity(count);
    for (card, _) in cards {
        if out.len() == count {
            break;
        }
        let topic = card
            .interview
            .as_ref()
            .and_then(|i| i.scope_refs.first())
            .map_or("", String::as_str);
        let n = per_topic.entry(topic).or_default();
        if *n < PER_TOPIC {
            *n += 1;
            out.push(card);
        }
    }
    out
}

fn iso(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainReadiness {
    pub id: String,
    pub name: String,
    pub pool_cards: usize,
    pub answered_cards: usize,
    /// Average of each answered card's latest score; `None` before any answer.
    pub score: Option<f64>,
    pub last_answered_at: Option<String>,
    pub last_finished_at: Option<String>,
    pub ready: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readiness {
    /// Every domain ready; false while the scope has no domains.
    pub ready: bool,
    /// Which score counted (`self` or `ai`).
    pub basis: ScoreBasis,
    pub min_cards: usize,
    pub threshold: f64,
    pub window_days: i64,
    pub domains: Vec<DomainReadiness>,
}

/// Readiness per domain (`docs/INTERVIEW_RESEARCH.md` §3.3): latest-score average ≥ 3.0 over
/// at least [`MIN_CARDS`] cards, and a session finished in the last [`WINDOW_DAYS`] days.
/// Answers for cards no longer in the store do not count.
#[must_use]
pub fn readiness(
    scope: &InterviewScope,
    cards: &[Card],
    answers: &[MockAnswerRow],
    finished: &[(String, DateTime<Utc>)],
    now: DateTime<Utc>,
) -> Readiness {
    readiness_by(scope, cards, answers, finished, now, ScoreBasis::SelfScore)
}

/// [`readiness`] on the given basis.
#[must_use]
pub fn readiness_by(
    scope: &InterviewScope,
    cards: &[Card],
    answers: &[MockAnswerRow],
    finished: &[(String, DateTime<Utc>)],
    now: DateTime<Utc>,
    basis: ScoreBasis,
) -> Readiness {
    let last = latest_by(answers, basis);
    let since = now - Duration::days(WINDOW_DAYS);
    let domains: Vec<DomainReadiness> = scope
        .domains
        .iter()
        .map(|d| {
            let (mut pool_cards, mut answered, mut sum) = (0usize, 0usize, 0usize);
            let mut last_answered: Option<DateTime<Utc>> = None;
            for c in pool(cards, &d.id) {
                pool_cards += 1;
                if let Some(l) = last.get(c.id.as_str()) {
                    answered += 1;
                    sum += usize::from(l.score);
                    last_answered = last_answered.max(Some(l.at));
                }
            }
            let last_finished = finished
                .iter()
                .filter(|(dom, _)| *dom == d.id)
                .map(|&(_, at)| at)
                .max();
            // Integer compare: 3.0 is inclusive without float rounding.
            let ready = answered >= MIN_CARDS
                && sum >= usize::from(THRESHOLD) * answered
                && last_finished.is_some_and(|f| f >= since);
            #[allow(clippy::cast_precision_loss)]
            let average = (answered > 0).then(|| sum as f64 / answered as f64);
            DomainReadiness {
                id: d.id.clone(),
                name: d.name.clone(),
                pool_cards,
                answered_cards: answered,
                score: average,
                last_answered_at: last_answered.map(iso),
                last_finished_at: last_finished.map(iso),
                ready,
            }
        })
        .collect();
    Readiness {
        ready: !domains.is_empty() && domains.iter().all(|d| d.ready),
        basis,
        min_cards: MIN_CARDS,
        threshold: f64::from(THRESHOLD),
        window_days: WINDOW_DAYS,
        domains,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::model::{
        Attribution, Difficulty, Interview, InterviewDomain, InterviewTargets, Reuse, ReviewTarget,
        ScopeTopic, Status,
    };
    use chrono::TimeZone;

    fn t0() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 31, 3, 0, 0).unwrap()
    }

    fn card(id: &str, domain: &str, scope: &str, card_type: CardType) -> Card {
        Card {
            id: id.into(),
            topic_id: "system-design".into(),
            source_id: "s".into(),
            card_type,
            difficulty: Difficulty::Basic,
            roles: vec![],
            status: Status::Draft,
            prompt_md: String::new(),
            explanation_md: Some(String::new()),
            choices: None,
            answer_index: None,
            rubric: None,
            exam_standards: vec![],
            review_target: ReviewTarget {
                note_id: None,
                segment: None,
                card_id: None,
            },
            attribution: Attribution {
                source_id: "s".into(),
                license: String::new(),
                reuse: Reuse::LinkOnly,
                attribution: String::new(),
                url: String::new(),
            },
            follow_ups: None,
            topic_path: vec![],
            interview: (!domain.is_empty()).then(|| Interview {
                scope_refs: vec![scope.into()],
                domain: domain.into(),
                core_answer_ko: String::new(),
                pitfalls: vec![],
                references: vec![],
                coding: None,
                template: None,
            }),
        }
    }

    fn sd(id: &str, scope: &str) -> Card {
        card(id, "sd", scope, CardType::Concept)
    }

    fn answer(card: &str, score: u8, at: DateTime<Utc>) -> MockAnswerRow {
        MockAnswerRow {
            session_id: 1,
            card_id: card.into(),
            self_score: score,
            elapsed_sec: 60,
            answered_at: at,
            ai_score: None,
        }
    }

    fn ids(cards: &[&Card]) -> Vec<String> {
        cards.iter().map(|c| c.id.clone()).collect()
    }

    #[test]
    fn plan_orders_by_tier_with_unseen_between_2_and_3() {
        let cards: Vec<Card> = ["a", "b", "c", "d", "e"]
            .iter()
            .enumerate()
            .map(|(i, id)| sd(id, &format!("sd-t{i}")))
            .collect();
        let at = t0();
        let answers = [
            answer("a", 4, at),
            answer("b", 3, at),
            answer("d", 2, at),
            answer("e", 1, at),
        ];
        let last = latest(&answers);
        let got = plan(cards.iter(), &last, 7, 10);
        assert_eq!(ids(&got), ["e", "d", "c", "b", "a"]);
    }

    #[test]
    fn plan_takes_the_longest_unseen_first_within_a_tier() {
        let cards = [sd("a", "sd-a"), sd("b", "sd-b"), sd("c", "sd-c")];
        let answers = [
            answer("a", 1, t0() + Duration::hours(2)),
            answer("b", 1, t0()),
            answer("c", 1, t0() + Duration::hours(1)),
        ];
        let got = plan(cards.iter(), &latest(&answers), 1, 3);
        assert_eq!(ids(&got), ["b", "c", "a"]);
    }

    #[test]
    fn a_later_score_replaces_an_earlier_one() {
        let cards = [sd("a", "sd-a"), sd("b", "sd-b")];
        // a was weak, then strong: now behind the unseen b.
        let answers = [
            answer("a", 1, t0()),
            answer("a", 4, t0() + Duration::days(1)),
        ];
        let got = plan(cards.iter(), &latest(&answers), 1, 2);
        assert_eq!(ids(&got), ["b", "a"]);
    }

    #[test]
    fn plan_caps_each_scope_topic_at_two() {
        let cards = [
            sd("a1", "sd-cache"),
            sd("a2", "sd-cache"),
            sd("a3", "sd-cache"),
            sd("b1", "sd-queue"),
        ];
        let got = plan(cards.iter(), &HashMap::new(), 3, 4);
        assert_eq!(got.len(), 3);
        assert_eq!(
            got.iter()
                .filter(|c| c.interview.as_ref().unwrap().scope_refs[0] == "sd-cache")
                .count(),
            2
        );
    }

    #[test]
    fn same_seed_same_order_and_seeds_differ() {
        let cards: Vec<Card> = (0..12)
            .map(|i| sd(&format!("c{i:02}"), &format!("sd-t{i}")))
            .collect();
        let none = HashMap::new();
        let a = ids(&plan(cards.iter(), &none, 42, 12));
        assert_eq!(a, ids(&plan(cards.iter(), &none, 42, 12)));
        assert_ne!(a, ids(&plan(cards.iter(), &none, 43, 12)));
    }

    #[test]
    fn pool_keeps_the_domain_s_interview_cards_only() {
        let cards = [
            sd("a", "sd-cache"),
            card("legacy", "", "", CardType::Concept),
            card("m", "ml", "ml-eval", CardType::Open),
            card("q", "sd", "sd-cache", CardType::Mcq),
        ];
        let got: Vec<&str> = pool(&cards, "sd").map(|c| c.id.as_str()).collect();
        assert_eq!(got, ["a"]);
    }

    #[test]
    fn suggested_time_by_type_and_template() {
        let mut design = card("d", "sd", "sd-cases", CardType::Open);
        design.interview.as_mut().unwrap().template = Some("design".into());
        assert_eq!(suggested_sec(&design), 2100);
        assert_eq!(suggested_sec(&card("o", "sd", "sd-x", CardType::Open)), 480);
        assert_eq!(suggested_sec(&sd("c", "sd-x")), 180);
    }

    fn scope() -> InterviewScope {
        let domain = |id: &str| InterviewDomain {
            id: id.into(),
            name: id.to_uppercase(),
            card_topics: vec![],
            topics: vec![ScopeTopic {
                id: format!("{id}-x"),
                name: String::new(),
                template: None,
            }],
        };
        InterviewScope {
            id: "t".into(),
            name: "t".into(),
            targets: InterviewTargets {
                per_topic: 3,
                per_domain: 40,
            },
            domains: vec![domain("sd"), domain("ml")],
        }
    }

    /// `n` sd cards scored `scores` in turn, plus one ml card scored 4 — and finished sessions.
    fn world(n: usize, scores: &[u8]) -> (Vec<Card>, Vec<MockAnswerRow>) {
        let mut cards: Vec<Card> = (0..n).map(|i| sd(&format!("s{i:02}"), "sd-x")).collect();
        let mut answers: Vec<MockAnswerRow> = cards
            .iter()
            .zip(scores.iter().cycle())
            .map(|(c, &s)| answer(&c.id, s, t0()))
            .collect();
        cards.push(card("m0", "ml", "ml-x", CardType::Concept));
        answers.push(answer("m0", 4, t0()));
        (cards, answers)
    }

    fn sd_of(r: &Readiness) -> &DomainReadiness {
        r.domains.iter().find(|d| d.id == "sd").unwrap()
    }

    #[test]
    fn readiness_needs_ten_cards_and_a_three_average_inclusive() {
        let fin = [("sd".to_owned(), t0())];
        let (c, a) = world(9, &[4]);
        let r = readiness(&scope(), &c, &a, &fin, t0());
        assert!(!sd_of(&r).ready, "9 cards");
        assert_eq!(sd_of(&r).answered_cards, 9);

        // 10 cards averaging exactly 3.0: ready (inclusive).
        let (c, a) = world(10, &[3]);
        let r = readiness(&scope(), &c, &a, &fin, t0());
        assert!(sd_of(&r).ready);
        assert_eq!(sd_of(&r).score, Some(3.0));

        // 2.9 (one 2 among ten 3s): not ready.
        let (c, mut a) = world(10, &[3]);
        a[0].self_score = 2;
        let r = readiness(&scope(), &c, &a, &fin, t0());
        assert!(!sd_of(&r).ready);
    }

    #[test]
    fn readiness_window_is_fourteen_days_back_from_now() {
        let (c, a) = world(10, &[4]);
        let at = |d: Duration| [("sd".to_owned(), t0() - d)];
        let inside = at(Duration::days(13) + Duration::hours(23));
        let outside = at(Duration::days(14) + Duration::hours(1));
        assert!(sd_of(&readiness(&scope(), &c, &a, &inside, t0())).ready);
        assert!(!sd_of(&readiness(&scope(), &c, &a, &outside, t0())).ready);
        assert!(!sd_of(&readiness(&scope(), &c, &a, &[], t0())).ready);
    }

    #[test]
    fn overall_needs_every_domain() {
        let (c, a) = world(10, &[4]);
        let sd_only = [("sd".to_owned(), t0())];
        let r = readiness(&scope(), &c, &a, &sd_only, t0());
        assert!(sd_of(&r).ready);
        assert!(!r.ready, "ml has one card and no session");
        let empty = InterviewScope::default();
        assert!(!readiness(&empty, &c, &a, &sd_only, t0()).ready);
    }

    #[test]
    fn answers_for_cards_gone_from_the_store_do_not_count() {
        let (c, mut a) = world(10, &[4]);
        a.push(answer("gone", 1, t0()));
        let r = readiness(&scope(), &c, &a, &[("sd".to_owned(), t0())], t0());
        assert_eq!(sd_of(&r).answered_cards, 10);
        assert!(sd_of(&r).ready);
    }
}
