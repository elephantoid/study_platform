//! Content loaded from `content/` at startup and held in memory.
//!
//! Requests never touch the filesystem: ids from the URL are only map keys, so a request
//! cannot reach a path outside the loaded set.

mod loader;
pub mod model;
mod schema;

use std::collections::HashMap;

pub use loader::{
    LoadError, PAST_EXAM_LICENSE, PRIVATE_LICENSES, SELF_OWNED, load, load_with_private,
};
use model::{Card, ExamSpec, InterviewScope, Topic};

#[derive(Debug)]
pub struct Store {
    /// Sorted by id so list responses are stable.
    cards: Vec<Card>,
    by_id: HashMap<String, usize>,
    topics: Vec<Topic>,
    source_ids: Vec<String>,
    /// Exam standards from `pipeline/manifests/exams/` (sorted by standard), with the mock-exam
    /// spec when the manifest has an `examSpec` (a `trackSpec`-only exam has none).
    exams: Vec<(String, Option<ExamSpec>)>,
    /// Interview scope from `pipeline/manifests/interview/` (CONTRACT §3.6); empty if none.
    interview: InterviewScope,
    /// Hidden tests of self-made coding problems, by (card id, problem slug)
    /// (`content/judge/`, B2). Never served; only the judge runs them.
    judge: HashMap<(String, String), String>,
}

impl Store {
    pub(crate) fn new(
        mut cards: Vec<Card>,
        topics: Vec<Topic>,
        mut source_ids: Vec<String>,
        mut exams: Vec<(String, Option<ExamSpec>)>,
    ) -> Self {
        exams.sort_by(|a, b| a.0.cmp(&b.0));
        cards.sort_by(|a, b| a.id.cmp(&b.id));
        source_ids.sort();
        let by_id = cards
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id.clone(), i))
            .collect();
        Self {
            cards,
            by_id,
            topics,
            source_ids,
            exams,
            interview: InterviewScope::default(),
            judge: HashMap::new(),
        }
    }

    /// Attaches the hidden tests (`content/judge/`).
    #[must_use]
    pub(crate) fn with_judge(mut self, judge: HashMap<(String, String), String>) -> Self {
        self.judge = judge;
        self
    }

    /// The hidden test of one self-made coding problem, if it has one.
    #[must_use]
    pub fn judge_test(&self, card: &str, slug: &str) -> Option<&str> {
        self.judge
            .get(&(card.to_owned(), slug.to_owned()))
            .map(String::as_str)
    }

    /// Attaches the interview scope manifest (the mock-interview domains).
    #[must_use]
    pub(crate) fn with_interview(mut self, interview: InterviewScope) -> Self {
        self.interview = interview;
        self
    }

    /// The interview scope; `domains` is empty when the manifest is absent.
    #[must_use]
    pub fn interview(&self) -> &InterviewScope {
        &self.interview
    }

    #[must_use]
    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    #[must_use]
    pub fn card(&self, id: &str) -> Option<&Card> {
        self.by_id.get(id).map(|&i| &self.cards[i])
    }

    #[must_use]
    pub fn topics(&self) -> &[Topic] {
        &self.topics
    }

    #[must_use]
    pub fn topic_name(&self, id: &str) -> Option<&str> {
        self.topics
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.name.as_str())
    }

    #[must_use]
    pub fn has_topic(&self, id: &str) -> bool {
        self.topics.iter().any(|t| t.id == id)
    }

    /// Known exam standards (`$defs/examStandard` values that have a manifest).
    #[must_use]
    pub fn exam_standards(&self) -> Vec<&str> {
        self.exams.iter().map(|(s, _)| s.as_str()).collect()
    }

    #[must_use]
    pub fn exam_spec(&self, standard: &str) -> Option<&ExamSpec> {
        self.exams
            .iter()
            .find(|(s, _)| s == standard)
            .and_then(|(_, e)| e.as_ref())
    }

    #[must_use]
    pub fn has_source(&self, id: &str) -> bool {
        self.source_ids
            .binary_search_by(|s| s.as_str().cmp(id))
            .is_ok()
    }
}
