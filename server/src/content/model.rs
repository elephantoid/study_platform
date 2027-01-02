//! Typed views of `content/`. Field names and enums follow `content/schema.json` and
//! `docs/CONTRACT.md` §4; JSON is camelCase like the contract's TypeScript types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoleId {
    Mle,
    Rs,
    Agent,
    Ds,
    /// Exam track: 정보처리기사 필기 (owner decision 2026-12-02).
    Eip,
    /// Exam track: 투자자산운용사 (owner decision 2026-12-02, cards only in the private overlay).
    Cim,
    /// Exam track: 신용분석사 (owner decision 2026-12-02, cards only in the private overlay).
    Cca,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Draft,
    Reviewed,
    Published,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Basic,
    Intermediate,
    Advanced,
}

/// `question.type` in the schema. `concept` is a concept card (prompt + explanation);
/// `open` and `mcq` are quiz cards (the learner answers, then it is graded).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardType {
    Concept,
    Open,
    Mcq,
}

impl CardType {
    #[must_use]
    pub fn is_quiz(self) -> bool {
        matches!(self, Self::Open | Self::Mcq)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reuse {
    Verbatim,
    SummaryLink,
    LinkOnly,
}

/// One entry of `content/sources.yaml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub url: String,
    pub license: String,
    pub reuse: Reuse,
    pub attribution: String,
}

/// `examSpec` of `pipeline/manifests/exams/<standard>.json` (CONTRACT §3.2): the exam's structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamSpec {
    pub track: RoleId,
    pub root_topic: String,
    pub name: String,
    pub subjects: u32,
    pub questions_per_subject: u32,
    pub minutes: u32,
    pub subject_pass_ratio: f64,
    pub average_pass_ratio: f64,
    pub choice_count: usize,
}

/// `trackSpec` of `pipeline/manifests/exams/<standard>.json`: the track part of an exam whose
/// structure does not fit [`ExamSpec`] (cim·cca, CONTRACT §3.4). Every exam has one; for an
/// `examSpec` manifest it is taken from the examSpec.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackSpec {
    pub track: RoleId,
    pub root_topic: String,
    pub name: String,
    pub choice_count: usize,
}

/// One entry of `content/topics.yaml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFront {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub roles: BTreeMap<RoleId, u8>,
}

/// Frontmatter of `content/notes/<topicId>/<id>.md`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteFront {
    pub id: String,
    pub topic_id: String,
    pub source_id: String,
    pub canonical_url: String,
}

/// Frontmatter of `content/questions/<topicId>/<id>.md`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionFront {
    pub id: String,
    pub topic_id: String,
    pub source_id: String,
    #[serde(rename = "type")]
    pub card_type: CardType,
    pub difficulty: Difficulty,
    pub roles: Vec<RoleId>,
    pub choices: Option<Vec<String>>,
    pub answer_index: Option<usize>,
    pub rubric: Option<Rubric>,
    /// Optional only for exam-track concept cards (schema enforces the rest).
    #[serde(default)]
    pub review_target: ReviewTargetFront,
    pub status: Status,
    /// `hidden: {reason, decidedBy, date}` (CONTRACT §3). Only its presence matters here: the
    /// schema checks its shape and the loader leaves the card out of the store.
    pub hidden: Option<serde::de::IgnoredAny>,
    pub follow_ups: Option<Vec<FollowUp>>,
    /// Exam track only (CONTRACT §3.2); interview cards have neither.
    #[serde(default)]
    pub exam_standards: Vec<String>,
    #[serde(default)]
    pub syllabus_refs: Vec<String>,
    /// Required on cards in a manifest `volatile` item (CONTRACT §3.4); presence only, the schema
    /// checks the shape.
    pub basis: Option<serde::de::IgnoredAny>,
    pub as_of: Option<serde::de::IgnoredAny>,
    /// Past-exam provenance (CONTRACT §3.5). Never sent to clients: `refs[].answerIndex` is a key.
    pub past_exam: Option<PastExamFront>,
    /// Interview-track fields (CONTRACT §3.6). The schema makes them all-or-nothing with
    /// `scopeRefs`; the loader checks the refs against the scope manifest.
    #[serde(default)]
    pub scope_refs: Vec<String>,
    pub core_answer_ko: Option<String>,
    pub pitfalls: Option<Vec<String>>,
    pub references: Option<Vec<Reference>>,
    pub coding: Option<Coding>,
}

/// `question.references[]` (CONTRACT §3.6): the evidence for the card's claims.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reference {
    pub title: String,
    pub url: String,
}

/// `question.coding` (CONTRACT §3.6): a coding-pattern card. External problems carry a link only.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coding {
    pub pattern: String,
    pub problems: Vec<CodingProblem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodingProblem {
    pub title: String,
    pub self_made: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Self-made problems only: names the hidden test `content/judge/<cardId>/<slug>_test.py`
    /// (B2 hand-coding). The test itself is never sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    pub key_idea: String,
    pub time: String,
    pub space: String,
}

/// What an interview-track card adds to a [`Card`] (CONTRACT §3.6). Sent with the card; the UI
/// shows it only after the learner reveals the answer.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Interview {
    pub scope_refs: Vec<String>,
    /// Domain of the first scope ref (`pipeline/manifests/interview/*.json`).
    pub domain: String,
    pub core_answer_ko: String,
    pub pitfalls: Vec<String>,
    pub references: Vec<Reference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coding: Option<Coding>,
    /// Template of the first scope topic (`design` | `pattern`), if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

/// `pipeline/manifests/interview/bigtech-2027.json`: interview domains and their scope topics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InterviewScope {
    pub id: String,
    pub name: String,
    pub targets: InterviewTargets,
    pub domains: Vec<InterviewDomain>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InterviewTargets {
    pub per_topic: u32,
    pub per_domain: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InterviewDomain {
    pub id: String,
    pub name: String,
    pub card_topics: Vec<String>,
    pub topics: Vec<ScopeTopic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScopeTopic {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

/// `$defs/pastExam`, only the parts the loader cross-checks; the schema checks the rest.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PastExamFront {
    pub refs: Vec<PastExamRef>,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PastExamRef {
    pub answer_index: Option<usize>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewTargetFront {
    pub note_id: Option<String>,
    pub segment_id: Option<String>,
    /// A concept card to study after a wrong answer (exam track).
    pub card_id: Option<String>,
}

/// `$defs/rubric`. Kept server side for the grader; not sent to clients (CONTRACT §4
/// `QuestionView` has no rubric).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rubric {
    pub must_have: Vec<String>,
    pub criteria: Vec<Criterion>,
    #[serde(default)]
    pub deductions: Vec<Deduction>,
    pub model_answer_ko: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Criterion {
    pub id: String,
    pub desc: String,
    pub points: u32,
    /// A question that points at this criterion without giving its content (CONTRACT §3.1):
    /// what the AI interviewer asks when the model offers no usable question for it.
    #[serde(default, rename = "probeKo")]
    pub probe_ko: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Deduction {
    pub desc: String,
    /// Always negative (schema `maximum: -1`).
    pub points: i32,
}

/// `$defs/followUp` = CONTRACT `FollowUpItem`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowUp {
    pub id: String,
    pub order: u8,
    pub prompt_md: String,
    pub hint_ko: String,
    pub rubric_keywords: Vec<String>,
    pub model_answer_ko: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_feedback_ko: Option<String>,
    pub max_score: u32,
}

/// CONTRACT `Attribution`: source, license and a link to the original.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attribution {
    pub source_id: String,
    pub license: String,
    pub reuse: Reuse,
    pub attribution: String,
    pub url: String,
}

/// A lecture segment resolved from `pipeline/manifests/videos.json`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentRef {
    pub id: String,
    pub lecture_id: String,
    pub video_id: String,
    pub start_sec: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewTarget {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment: Option<SegmentRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
}

/// A card ready to serve. Built once at startup; never mutated.
#[derive(Debug, Clone)]
pub struct Card {
    pub id: String,
    pub topic_id: String,
    pub source_id: String,
    pub card_type: CardType,
    pub difficulty: Difficulty,
    pub roles: Vec<RoleId>,
    pub status: Status,
    /// The `## 문제` section.
    pub prompt_md: String,
    /// The `## 해설` section. Required for concept and mcq cards and for every interview card
    /// (its deep answer); other open cards have none.
    pub explanation_md: Option<String>,
    pub choices: Option<Vec<String>>,
    /// mcq only. Server side: sent only in the `POST /api/attempts` result, never with the card.
    pub answer_index: Option<usize>,
    pub rubric: Option<Rubric>,
    /// `examStandards` (exam track). Empty for interview cards, which every standard filter keeps.
    pub exam_standards: Vec<String>,
    pub review_target: ReviewTarget,
    pub attribution: Attribution,
    pub follow_ups: Option<Vec<FollowUp>>,
    /// `topic_id` followed by its ancestors, for category filtering.
    pub topic_path: Vec<String>,
    /// Interview-track cards only (`scopeRefs`, CONTRACT §3.6): the mock-interview pool.
    pub interview: Option<Interview>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TypeCounts {
    pub concept: usize,
    pub quiz: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub roles: BTreeMap<RoleId, u8>,
    /// Cards in this topic and all of its descendants.
    pub card_counts: TypeCounts,
}
