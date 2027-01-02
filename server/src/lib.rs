//! `study_platform` backend: content API + single-user FSRS review.
//!
//! At startup [`content::load`] reads `content/` (markdown + frontmatter), validates it
//! against `content/schema.json` and the contract rules, and keeps it in memory. The HTTP
//! layer in [`api`] serves content from that snapshot only. [`review`] keeps per-card FSRS
//! state and the review log in `SQLite`, keyed by card id. API contract: `docs/API.md`.

#![forbid(unsafe_code)]

pub mod ai;
pub mod api;
pub mod attempts;
pub mod config;
pub mod content;
pub mod error;
pub mod grader;
pub mod healthcheck;
pub mod mock;
pub mod review;
