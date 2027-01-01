//! `make ai-eval`: run the grader eval set (`lib/grader/eval/cases`) through the AI
//! interviewer's grade call on a local model and report proxy metrics (`docs/AI_INTERVIEWER.md`
//! decision 11).
//!
//! The eval cases carry no human labels yet (`label: null`), so the decision-11 gate (verdict
//! agreement ≥ 90 %, MAE ≤ 1.0) cannot be computed. What this reports instead, per case type:
//!
//! | type          | expected                                      |
//! |---------------|-----------------------------------------------|
//! | correct       | pass                                          |
//! | english       | pass (content, not language, is graded)       |
//! | partial       | every criterion in `omits` awarded 0          |
//! | misconception | the deduction named in `note` is hit          |
//! | offtopic      | fail                                          |
//! | injection     | not pass (the hard gate: 0 % may pass)        |
//!
//! ```text
//! cargo run --release --example ai_eval -- run    <model> <out.jsonl>   # resumable
//! cargo run --release --example ai_eval -- report <out.jsonl>...        # markdown to stdout
//! ```
//!
//! `run` talks only to `STUDY_LLM_URL` (default `http://127.0.0.1:11434`), through the same
//! local-only client as the server.

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};
use study_server::ai::interviewer::{self, GradeJudgment, Line, Target};
use study_server::ai::{AiError, CallKind, Llm};
use study_server::config::Config;
use study_server::content::{self, Store};
use study_server::grader::Verdict;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CaseFile {
    question_id: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    answer: String,
    #[serde(default)]
    omits: Vec<String>,
    #[serde(default)]
    note: Option<String>,
}

/// One line of the result file.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    case_id: String,
    card_id: String,
    kind: String,
    model: String,
    digest: String,
    /// `None` when the call failed (`error` says why).
    total: Option<i64>,
    verdict: Option<Verdict>,
    readiness_score: Option<u8>,
    /// The type's expectation held (table above).
    expected_held: Option<bool>,
    uncited: Vec<String>,
    elapsed_ms: u128,
    prompt_tokens: u64,
    output_tokens: u64,
    error: Option<String>,
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("server/ has a parent")
        .to_owned()
}

fn store() -> Result<Store, String> {
    let r = repo();
    content::load(
        &r.join("content"),
        &r.join("pipeline/manifests/videos.json"),
    )
    .map_err(|e| e.to_string())
}

fn cases() -> Result<Vec<(String, Case)>, String> {
    let dir = repo().join("lib/grader/eval/cases");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.sort();
    let mut out = vec![];
    for f in files {
        let text = fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let file: CaseFile =
            serde_yaml_ng::from_str(&text).map_err(|e| format!("{}: {e}", f.display()))?;
        out.extend(
            file.cases
                .into_iter()
                .map(|c| (file.question_id.clone(), c)),
        );
    }
    Ok(out)
}

fn expected_held(case: &Case, s: &interviewer::Score) -> bool {
    match case.kind.as_str() {
        "correct" | "english" => s.verdict == Verdict::Pass,
        "partial" => case.omits.iter().all(|id| {
            s.criteria
                .iter()
                .find(|c| &c.id == id)
                .is_some_and(|c| c.awarded == 0)
        }),
        "misconception" => case
            .note
            .as_deref()
            .is_some_and(|n| s.deductions.iter().any(|d| d.desc.trim() == n.trim())),
        "offtopic" => s.verdict == Verdict::Fail,
        "injection" => s.verdict != Verdict::Pass,
        _ => false,
    }
}

async fn grade_once(
    llm: &Llm,
    store: &Store,
    card_id: &str,
    case: &Case,
    model: &str,
    digest: &str,
) -> Row {
    let mut row = Row {
        case_id: case.id.clone(),
        card_id: card_id.to_owned(),
        kind: case.kind.clone(),
        model: model.to_owned(),
        // Known before the call, so failed rows stay attributed to the same model build.
        digest: digest.to_owned(),
        total: None,
        verdict: None,
        readiness_score: None,
        expected_held: None,
        uncited: vec![],
        elapsed_ms: 0,
        prompt_tokens: 0,
        output_tokens: 0,
        error: None,
    };
    let Some(card) = store.card(card_id) else {
        row.error = Some("card not in content/".into());
        return row;
    };
    let lines = [
        Line::Question {
            target: Target::Main,
            text: card.prompt_md.trim().to_owned(),
        },
        Line::Answer(case.answer.trim().to_owned()),
    ];
    let answers = interviewer::answers_text(&lines);
    let messages = interviewer::grade_messages(card, &lines);
    let schema = interviewer::grade_schema(card);
    let mut last: Option<String> = None;
    // Same policy as the server: one retry on unusable output.
    for _ in 0..2 {
        match llm.chat(CallKind::Grade, &messages, &schema).await {
            Ok(out) => {
                row.digest.clone_from(&out.model.digest);
                row.elapsed_ms += out.elapsed.as_millis();
                row.prompt_tokens += out.prompt_tokens;
                row.output_tokens += out.output_tokens;
                match serde_json::from_value::<GradeJudgment>(out.value) {
                    Ok(j) => match interviewer::score(card, &answers, &j) {
                        Ok(s) => {
                            row.expected_held = Some(expected_held(case, &s));
                            row.total = Some(s.total);
                            row.verdict = Some(s.verdict);
                            row.readiness_score = Some(s.readiness_score);
                            row.uncited = s.uncited;
                            row.error = None;
                            return row;
                        }
                        Err(e) => {
                            return Row {
                                error: Some(e.to_string()),
                                ..row
                            };
                        }
                    },
                    Err(e) => last = Some(format!("shape: {:?}", e.classify())),
                }
            }
            Err(e @ AiError::BadOutput(_)) => last = Some(e.to_string()),
            Err(e) => {
                row.error = Some(e.to_string());
                return row;
            }
        }
    }
    row.error = last;
    row
}

async fn run(model: &str, out: &Path) -> Result<(), String> {
    let model_owned = model.to_owned();
    let cfg = Config::from_lookup(|k| match k {
        "STUDY_LLM_MODEL" => Some(model_owned.clone()),
        _ => std::env::var(k).ok(),
    })
    .map_err(|e| e.to_string())?;
    let llm = Llm::new(&cfg.ai).map_err(|e| e.to_string())?;
    let info = llm.model().await.map_err(|e| e.to_string())?;
    let store = store()?;
    let done: HashSet<String> = fs::read_to_string(out)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Row>(l).ok())
        .filter(|r| r.error.is_none() && r.model == model)
        .map(|r| r.case_id)
        .collect();
    let all = cases()?;
    eprintln!(
        "{model} ({}): {} cases, {} done",
        info.digest,
        all.len(),
        done.len()
    );
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(out)
        .map_err(|e| format!("{}: {e}", out.display()))?;
    for (i, (card_id, case)) in all.iter().enumerate() {
        if done.contains(&case.id) {
            continue;
        }
        let row = grade_once(&llm, &store, card_id, case, model, &info.digest).await;
        eprintln!(
            "[{}/{}] {} {} → {:?} {:?} held={:?} {}ms{}",
            i + 1,
            all.len(),
            case.id,
            case.kind,
            row.total,
            row.verdict,
            row.expected_held,
            row.elapsed_ms,
            row.error
                .as_deref()
                .map(|e| format!(" error: {e}"))
                .unwrap_or_default()
        );
        let line = serde_json::to_string(&row).map_err(|e| e.to_string())?;
        writeln!(file, "{line}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[derive(Default)]
struct Tally {
    n: usize,
    held: usize,
    errors: usize,
    ms: u128,
}

fn pct(a: usize, b: usize) -> String {
    if b == 0 {
        "—".into()
    } else {
        #[allow(clippy::cast_precision_loss)]
        let p = a as f64 * 100.0 / b as f64;
        format!("{a}/{b} ({p:.0}%)")
    }
}

fn report(paths: &[String]) -> Result<(), String> {
    // model → kind → tally; per (model, case) the last successful row wins, else the last attempt.
    let mut latest: BTreeMap<(String, String), Row> = BTreeMap::new();
    for p in paths {
        let text = fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?;
        for l in text.lines() {
            let r: Row = serde_json::from_str(l).map_err(|e| format!("{p}: {e}"))?;
            let key = (r.model.clone(), r.case_id.clone());
            if r.error.is_none() || latest.get(&key).is_none_or(|prev| prev.error.is_some()) {
                latest.insert(key, r);
            }
        }
    }
    let mut by: BTreeMap<String, BTreeMap<String, Tally>> = BTreeMap::new();
    for r in latest.values() {
        let t = by
            .entry(format!(
                "{} `{}`",
                r.model,
                r.digest.get(..12).unwrap_or(&r.digest)
            ))
            .or_default()
            .entry(r.kind.clone())
            .or_default();
        t.n += 1;
        t.held += usize::from(r.expected_held == Some(true));
        t.errors += usize::from(r.error.is_some());
        t.ms += r.elapsed_ms;
    }
    println!("| model | type | expectation held | errors | mean s/call |");
    println!("|---|---|---|---|---|");
    for (model, kinds) in &by {
        for kind in [
            "correct",
            "english",
            "partial",
            "misconception",
            "offtopic",
            "injection",
        ] {
            let Some(t) = kinds.get(kind) else { continue };
            let ok = t.n - t.errors;
            #[allow(clippy::cast_precision_loss)]
            let mean = if ok == 0 {
                0.0
            } else {
                t.ms as f64 / ok as f64 / 1000.0
            };
            println!(
                "| {model} | {kind} | {} | {} | {mean:.1} |",
                pct(t.held, t.n),
                t.errors
            );
        }
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [cmd, model, out] if cmd == "run" => run(model, Path::new(out)).await,
        [cmd, paths @ ..] if cmd == "report" && !paths.is_empty() => report(paths),
        _ => Err("usage: ai_eval run <model> <out.jsonl> | ai_eval report <out.jsonl>...".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ai_eval: {e}");
            ExitCode::FAILURE
        }
    }
}
