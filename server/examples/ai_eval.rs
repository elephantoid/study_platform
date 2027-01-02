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
//! cargo run --release --example ai_eval -- turns  <model> <out.jsonl> [--loose|--sd]
//! cargo run --release --example ai_eval -- sd     <model> <out.jsonl> <card-id>...
//! cargo run --release --example ai_eval -- parrot <model> <out.jsonl> [condition...] [set=lecture] [set=sd]
//! ```
//!
//! `parrot` is Sentinel's N-1 experiment: each `partial` case (`set=lecture`) or each system
//! design card with a weak main answer (`set=sd`) or the other criteria as the main answer
//! (`set=sd-partial`), then the code follow-up for one open
//! criterion answered under a condition: `baseline` (no follow-up), `legacy`/`current` (the
//! pre-N-1 or today's question said back word for word — the echo filter drops these), `shrug`
//! and `shrug2` (two wordings of "I don't know": their difference is the noise) and
//! `paraphrase` (today's question said back in the model's own words, which the echo filter
//! cannot catch: the test of whether a question gives its criterion away).
//!
//! `turns` plays one interview per eval card through the real turn call (B-1 regression): the
//! `partial` case answers the main question, every follow-up is answered "잘 모르겠습니다.",
//! and the server's own `verify_turn` + `select_next` pick each next question. It records
//! format violations (candidate targets outside the card's set, unusable outputs retried) and
//! how many follow-ups were asked. `--loose` uses the schema from before the fix (candidate
//! `target` a free string) to reproduce the bug.
//!
//! `sd` plays the named cards the way a strong candidate would (the 502 after redeploy
//! b3c6a4e: long system-design answers, then the turn after a card follow-up): the main
//! question is answered with `rubric.modelAnswerKo`, each card follow-up with its own
//! `modelAnswerKo`, any other question "잘 모르겠습니다.". Both modes record every turn call's
//! output tokens and the calls cut off at `num_predict` (the server then lets the code pick
//! the question, as here).
//!
//! `run` talks only to `STUDY_LLM_URL` (default `http://127.0.0.1:11434`), through the same
//! local-only client as the server.

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use study_server::ai::interviewer::{
    self, GradeJudgment, Line, MAX_FOLLOW_UPS, MIN_FOLLOW_UPS, Target, TurnJudgment,
};
use study_server::ai::ollama::Timeouts;
use study_server::ai::{AiError, CallKind, ChatMessage, Llm, Role};
use study_server::config::Config;
use study_server::content::model::Card;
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
    let messages = interviewer::grade_messages(card, &lines, None);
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

// ---------- turns (B-1) ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TurnRecord {
    attempts: u32,
    /// `eval_count` of each call; `num_predict` for a call that was cut off.
    output_tokens: Vec<u64>,
    /// Calls cut off at `num_predict`: no claim is used, the code picks the question.
    cut_off: u32,
    candidates: usize,
    /// Candidates whose `target` is not one of the card's (`criterion:ID`, `pitfall:N`,
    /// `followUp:ID`): the question is lost.
    bad_targets: Vec<String>,
    /// `None`: the interview ended.
    next_target: Option<String>,
    next_question: Option<String>,
    from_model: Option<bool>,
    elapsed_ms: u128,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TurnRow {
    card_id: String,
    model: String,
    digest: String,
    schema: &'static str,
    /// `shrug`: every follow-up answered "잘 모르겠습니다."; `card`: see `sd`.
    answers: &'static str,
    has_card_follow_ups: bool,
    turns: Vec<TurnRecord>,
    follow_ups: usize,
    /// At least `MIN_FOLLOW_UPS` follow-ups were asked (the interview's own rule).
    reached_min: bool,
    /// Turn outputs with at least one bad target, or retried as unusable.
    format_violations: usize,
    error: Option<String>,
}

fn card_targets(schema: &Value) -> Vec<String> {
    schema["properties"]["candidates"]["items"]["properties"]["target"]["enum"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// The answer to a follow-up: the card follow-up's own model answer (`sd`), else a shrug.
fn follow_up_answer(card: &Card, target: &Target, card_answers: bool) -> String {
    match target {
        Target::FollowUp(id) if card_answers => card
            .follow_ups
            .iter()
            .flatten()
            .find(|f| &f.id == id)
            .map(|f| f.model_answer_ko.trim().to_owned()),
        _ => None,
    }
    .unwrap_or_else(|| "잘 모르겠습니다.".into())
}

async fn interview(
    llm: &Llm,
    card: &Card,
    answer: &str,
    topic: &str,
    loose: bool,
    row: &mut TurnRow,
) -> Result<(), String> {
    let card_answers = row.answers == "card";
    let pinned = interviewer::turn_schema(card);
    let allowed = card_targets(&pinned);
    let mut schema = pinned;
    if loose {
        schema["properties"]["candidates"]["items"]["properties"]["target"] =
            json!({"type": "string"});
    }
    let mut lines = vec![
        Line::Question {
            target: Target::Main,
            text: card.prompt_md.trim().to_owned(),
        },
        Line::Answer(answer.trim().to_owned()),
    ];
    let mut asked: Vec<Target> = vec![];
    while asked.len() < MAX_FOLLOW_UPS {
        let messages = interviewer::turn_messages(card, &lines, interviewer::Context::default());
        let mut rec = TurnRecord {
            attempts: 0,
            output_tokens: vec![],
            cut_off: 0,
            candidates: 0,
            bad_targets: vec![],
            next_target: None,
            next_question: None,
            from_model: None,
            elapsed_ms: 0,
        };
        // Same policy as the server (`session::call`): one retry on unusable output; a cut-off
        // answer is not retried and no claim of it is used (`session` turn route).
        let mut judgment = None;
        let mut last = String::new();
        for _ in 0..2 {
            rec.attempts += 1;
            match llm.chat(CallKind::Turn, &messages, &schema).await {
                Ok(out) => {
                    row.digest.clone_from(&out.model.digest);
                    rec.elapsed_ms += out.elapsed.as_millis();
                    rec.output_tokens.push(out.output_tokens);
                    match serde_json::from_value::<TurnJudgment>(out.value) {
                        Ok(j) => {
                            judgment = Some(j);
                            break;
                        }
                        Err(e) => last = format!("shape: {:?}", e.classify()),
                    }
                }
                Err(AiError::CutOff) => {
                    rec.cut_off += 1;
                    rec.output_tokens
                        .push(u64::from(CallKind::Turn.num_predict()));
                    judgment = Some(TurnJudgment::default());
                    break;
                }
                Err(e @ AiError::BadOutput(_)) => last = e.to_string(),
                Err(e) => return Err(e.to_string()),
            }
        }
        let Some(j) = judgment else {
            row.format_violations += 1;
            row.turns.push(rec);
            return Err(last);
        };
        rec.candidates = j.candidates.len();
        rec.bad_targets = j
            .candidates
            .iter()
            .map(|c| c.target.trim().to_owned())
            .filter(|t| !allowed.contains(t))
            .collect();
        row.format_violations += usize::from(rec.attempts > 1 || !rec.bad_targets.is_empty());
        let cov = interviewer::verify_turn(card, &interviewer::answers_text(&lines), &j);
        let next = interviewer::select_next(card, &cov, &asked, topic);
        let done = next.is_none();
        if let Some(n) = next {
            rec.next_target = Some(n.target.to_string());
            rec.next_question = Some(n.question.clone());
            rec.from_model = Some(n.from_model);
            lines.push(Line::Question {
                target: n.target.clone(),
                text: n.question,
            });
            lines.push(Line::Answer(follow_up_answer(
                card,
                &n.target,
                card_answers,
            )));
            asked.push(n.target);
        }
        row.turns.push(rec);
        if done {
            break;
        }
    }
    row.follow_ups = asked.len();
    Ok(())
}

/// `(card id, main answer)` per interview, all eval cards answered by their `partial` case.
fn eval_interviews() -> Result<Vec<(String, String)>, String> {
    // One interview per eval card, answered by its `partial` case (the first case otherwise).
    let mut by_card: BTreeMap<String, Case> = BTreeMap::new();
    for (card_id, case) in cases()? {
        let replace = by_card
            .get(&card_id)
            .is_none_or(|c| c.kind != "partial" && case.kind == "partial");
        if replace {
            by_card.insert(card_id, case);
        }
    }
    Ok(by_card.into_iter().map(|(id, c)| (id, c.answer)).collect())
}

/// `(card id, main answer)` per named card, answered by its `rubric.modelAnswerKo`.
/// Which interviews `turns` runs.
enum Pick<'a> {
    /// Every eval card, answered by its `partial` case.
    Eval,
    /// The named cards, answered by their `rubric.modelAnswerKo`.
    Cards(&'a [String]),
    /// Every system design card, answered by [`WEAK_ANSWER`] so criteria stay missing and the
    /// probeKo after the card follow-ups is reachable.
    SdWeak,
}

/// `(card id, answer)` per system design card, the answer being [`WEAK_ANSWER`].
fn weak_sd_interviews(store: &Store) -> Vec<(String, String)> {
    store
        .cards()
        .iter()
        .filter(|c| c.id.starts_with("io-sd-"))
        .map(|c| (c.id.clone(), WEAK_ANSWER.to_owned()))
        .collect()
}

fn card_interviews(store: &Store, ids: &[String]) -> Result<Vec<(String, String)>, String> {
    ids.iter()
        .map(|id| {
            let card = store
                .card(id)
                .ok_or_else(|| format!("{id}: no such card"))?;
            let answer = card
                .rubric
                .as_ref()
                .map(|r| r.model_answer_ko.clone())
                .ok_or_else(|| format!("{id}: no rubric"))?;
            Ok((id.clone(), answer))
        })
        .collect()
}

async fn turns(model: &str, out: &Path, loose: bool, pick: Pick<'_>) -> Result<(), String> {
    let model_owned = model.to_owned();
    let cfg = Config::from_lookup(|k| match k {
        "STUDY_LLM_MODEL" => Some(model_owned.clone()),
        _ => std::env::var(k).ok(),
    })
    .map_err(|e| e.to_string())?;
    // `AI_EVAL_TURN_TIMEOUT_S`: a longer turn timeout when another eval shares Ollama (its
    // calls queue ahead); output tokens and cut-offs do not depend on it.
    let mut timeouts = Timeouts::default();
    if let Some(s) = std::env::var("AI_EVAL_TURN_TIMEOUT_S")
        .ok()
        .and_then(|s| s.parse().ok())
    {
        timeouts.turn = std::time::Duration::from_secs(s);
    }
    let llm = Llm::with_timeouts(&cfg.ai, timeouts).map_err(|e| e.to_string())?;
    let info = llm.model().await.map_err(|e| e.to_string())?;
    let store = store()?;
    let (interviews, answers) = match pick {
        Pick::Cards(ids) => (card_interviews(&store, ids)?, "card"),
        Pick::Eval => (eval_interviews()?, "shrug"),
        Pick::SdWeak => (weak_sd_interviews(&store), "weak"),
    };
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(out)
        .map_err(|e| format!("{}: {e}", out.display()))?;
    let schema_name = if loose { "loose" } else { "pinned" };
    eprintln!(
        "{model} ({}) turns, schema {schema_name}, answers {answers}: {} cards",
        info.digest,
        interviews.len()
    );
    for (i, (card_id, answer)) in interviews.iter().enumerate() {
        let Some(card) = store.card(card_id) else {
            continue;
        };
        let mut row = TurnRow {
            card_id: card_id.clone(),
            model: model.to_owned(),
            digest: info.digest.clone(),
            schema: schema_name,
            answers,
            has_card_follow_ups: card.follow_ups.as_ref().is_some_and(|f| !f.is_empty()),
            turns: vec![],
            follow_ups: 0,
            reached_min: false,
            format_violations: 0,
            error: None,
        };
        if let Err(e) = interview(
            &llm,
            card,
            answer,
            store.topic_name(&card.topic_id).unwrap_or(&card.topic_id),
            loose,
            &mut row,
        )
        .await
        {
            row.follow_ups = row.turns.iter().filter(|t| t.next_target.is_some()).count();
            row.error = Some(e);
        }
        row.reached_min = row.follow_ups >= MIN_FOLLOW_UPS;
        eprintln!(
            "[{}/{}] {card_id} follow-ups={} turn calls={} violations={} cut off={} tokens={:?}{}",
            i + 1,
            interviews.len(),
            row.follow_ups,
            row.turns.len(),
            row.format_violations,
            row.turns.iter().map(|t| t.cut_off).sum::<u32>(),
            row.turns
                .iter()
                .flat_map(|t| t.output_tokens.iter().copied())
                .collect::<Vec<_>>(),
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

// ---------- parrot (Sentinel N-1) ----------

/// The code question before N-1, kept only to reproduce the leak: the criterion `desc` with its
/// parentheses dropped and the statement ending turned into a request.
fn legacy_question(card: &Card, id: &str) -> Option<String> {
    const ENDINGS: [(&str, &str); 5] = [
        ("말한다", "말씀해"),
        ("든다", "들어"),
        ("짚는다", "짚어"),
        ("나눈다", "나눠"),
        ("한다", "해"),
    ];
    let desc = &card
        .rubric
        .as_ref()?
        .criteria
        .iter()
        .find(|c| c.id == id)?
        .desc;
    let mut depth = 0usize;
    let mut plain = String::new();
    for ch in desc.chars() {
        match ch {
            '(' | '（' => depth += 1,
            ')' | '）' if depth > 0 => depth -= 1,
            _ if depth == 0 => plain.push(ch),
            _ => {}
        }
    }
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain = plain.trim_end_matches(['.', ' ']);
    let body = ENDINGS
        .iter()
        .find_map(|(from, to)| {
            plain
                .strip_suffix(from)
                .map(|stem| format!("{stem}{to} 주시겠어요?"))
        })
        .unwrap_or_else(|| format!("{plain} — 이 부분을 설명해 주시겠어요?"));
    Some(format!("이 부분을 더 듣고 싶습니다. {body}"))
}

/// The question the server asks now for `id` when nothing else is left: `select_next` with `id`
/// the only open criterion, no model candidates and no card follow-ups.
fn current_question(card: &Card, id: &str, topic: &str) -> Option<String> {
    let bare = Card {
        follow_ups: None,
        ..card.clone()
    };
    let cov = interviewer::Coverage {
        criteria: card
            .rubric
            .as_ref()?
            .criteria
            .iter()
            .map(|c| {
                let s = if c.id == id {
                    interviewer::Status::Missing
                } else {
                    interviewer::Status::Covered
                };
                (c.id.clone(), s)
            })
            .collect(),
        ..interviewer::Coverage::default()
    };
    interviewer::select_next(&bare, &cov, &[], topic)
        .filter(|n| n.target == Target::Criterion(id.to_owned()))
        .map(|n| n.question)
}

/// One grade call with the server's retry policy.
async fn grade(
    llm: &Llm,
    card: &Card,
    lines: &[Line],
) -> Result<(interviewer::Score, u128), String> {
    let answers = interviewer::answers_text(lines);
    let messages = interviewer::grade_messages(card, lines, None);
    let schema = interviewer::grade_schema(card);
    let mut last = String::new();
    let mut elapsed = 0;
    for _ in 0..2 {
        match llm.chat(CallKind::Grade, &messages, &schema).await {
            Ok(out) => {
                elapsed += out.elapsed.as_millis();
                match serde_json::from_value::<GradeJudgment>(out.value) {
                    Ok(j) => {
                        return interviewer::score(card, &answers, &j)
                            .map(|s| (s, elapsed))
                            .map_err(|e| e.to_string());
                    }
                    Err(e) => last = format!("shape: {:?}", e.classify()),
                }
            }
            Err(e @ AiError::BadOutput(_)) => last = e.to_string(),
            Err(e) => return Err(e.to_string()),
        }
    }
    Err(last)
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParrotRow {
    case_id: String,
    card_id: String,
    criterion: String,
    /// `baseline` (main answer only), `legacy` (the pre-N-1 desc question, answered by repeating
    /// it), `current` (today's code question, answered by repeating it) or `shrug` (today's code
    /// question answered "잘 모르겠습니다.": what one more turn does on its own).
    condition: String,
    rep: usize,
    model: String,
    question: Option<String>,
    /// What the candidate said to the follow-up (`paraphrase`: the model's rewording).
    #[serde(default)]
    reply: Option<String>,
    /// The reply counted as an echo (`interviewer::echoes`) and was left out of grading.
    #[serde(default)]
    reply_echo: Option<bool>,
    /// A 4-letter run of the target criterion's desc the reply brings in that neither the main
    /// question nor the follow-up shows: the rewording added knowledge, so the row is not a
    /// paraphrase and is left out of the analysis.
    #[serde(default)]
    reply_leak: Option<String>,
    awarded: Option<i64>,
    points: Option<i64>,
    total: Option<i64>,
    verdict: Option<Verdict>,
    /// Every criterion's award, to see where a total moved.
    #[serde(default)]
    criteria: BTreeMap<String, i64>,
    elapsed_ms: u128,
    error: Option<String>,
}

impl ParrotRow {
    /// The scored fields of a row; the caller fills in which case it was.
    fn scored(r: &Result<(interviewer::Score, u128), String>, id: &str) -> Self {
        let c = r
            .as_ref()
            .ok()
            .and_then(|(s, _)| s.criteria.iter().find(|c| c.id == id));
        Self {
            case_id: String::new(),
            card_id: String::new(),
            criterion: String::new(),
            condition: String::new(),
            rep: 0,
            model: String::new(),
            question: None,
            reply: None,
            reply_echo: None,
            reply_leak: None,
            awarded: c.map(|c| c.awarded),
            points: c.map(|c| c.points),
            total: r.as_ref().ok().map(|(s, _)| s.total),
            verdict: r.as_ref().ok().map(|(s, _)| s.verdict),
            criteria: r.as_ref().map_or_else(
                |_| BTreeMap::new(),
                |(s, _)| {
                    s.criteria
                        .iter()
                        .map(|c| (c.id.clone(), c.awarded))
                        .collect()
                },
            ),
            elapsed_ms: r.as_ref().map_or(0, |(_, e)| *e),
            error: r.as_ref().err().cloned(),
        }
    }
}

/// A weak main answer for the system design cards, which have no eval cases: every criterion is
/// open, so the follow-up is the one for the criterion worth most.
const WEAK_ANSWER: &str = "중요한 주제라고 생각하지만, 세부 내용은 정확히 기억나지 않습니다.";

/// One parrot item: a case (or a system design card) and the criterion its follow-up asks for.
struct Item {
    case_id: String,
    card_id: String,
    criterion: String,
    answer: String,
    reps: usize,
}

/// `lecture`: every `partial` eval case and its first omitted criterion (`cs329z-2026au-l01-q09`,
/// Sentinel's card, `reps` times). `sd`: every system design card (`io-sd-*`) with
/// [`WEAK_ANSWER`] and its highest-scoring criterion (the first of equals). `sd-partial`: the
/// same criterion, with every other criterion's desc as the main answer (off the floor).
fn parrot_items(store: &Store, sets: &[&str], reps: usize) -> Result<Vec<Item>, String> {
    let mut out = vec![];
    if sets.contains(&"lecture") {
        for (card_id, case) in cases()? {
            if case.kind != "partial" || store.card(&card_id).is_none() {
                continue;
            }
            let Some(id) = case.omits.first() else {
                continue;
            };
            out.push(Item {
                reps: if card_id == "cs329z-2026au-l01-q09" {
                    reps
                } else {
                    1
                },
                criterion: id.clone(),
                answer: case.answer.trim().to_owned(),
                case_id: case.id,
                card_id,
            });
        }
    }
    if sets.contains(&"sd-partial") {
        for card in store.cards().iter().filter(|c| c.id.starts_with("io-sd-")) {
            let Some(r) = card.rubric.as_ref() else {
                continue;
            };
            let Some(best) = r.criteria.iter().map(|c| c.points).max() else {
                continue;
            };
            let Some(c) = r.criteria.iter().find(|c| c.points == best) else {
                continue;
            };
            // Every other criterion said as the candidate's own: a partial answer that leaves
            // exactly the target open, so a paraphrase can only score there.
            let answer = r
                .criteria
                .iter()
                .filter(|o| o.id != c.id)
                .map(|o| o.desc.trim().trim_end_matches('.').to_owned() + ".")
                .collect::<Vec<_>>()
                .join(" ");
            out.push(Item {
                case_id: format!("{}-partial", card.id),
                card_id: card.id.clone(),
                criterion: c.id.clone(),
                answer,
                reps: 1,
            });
        }
    }
    if sets.contains(&"sd") {
        for card in store.cards().iter().filter(|c| c.id.starts_with("io-sd-")) {
            let Some(r) = card.rubric.as_ref() else {
                continue;
            };
            let Some(best) = r.criteria.iter().map(|c| c.points).max() else {
                continue;
            };
            let Some(c) = r.criteria.iter().find(|c| c.points == best) else {
                continue;
            };
            out.push(Item {
                case_id: format!("{}-weak", card.id),
                card_id: card.id.clone(),
                criterion: c.id.clone(),
                answer: WEAK_ANSWER.to_owned(),
                reps: 1,
            });
        }
    }
    Ok(out)
}

/// The follow-up said back in the candidate's own words, with nothing added: what a candidate
/// who knows nothing but listens can say. One turn-kind call (thinking off, temperature 0).
async fn paraphrase(llm: &Llm, question: &str) -> Result<String, String> {
    let messages = [
        ChatMessage {
            role: Role::System,
            content: "너는 면접을 보는 지원자다. 이 주제를 전혀 모른다. 면접관의 질문을 듣고, \
                      질문이 묻는 내용을 네 말로 바꿔 평서문 한두 문장으로 되풀이해 답하라. \
                      질문에 없는 사실, 용어, 숫자, 예시, 이유는 하나도 덧붙이지 마라. \
                      질문 문장을 그대로 베끼지 말고 다른 표현으로 바꿔라."
                .into(),
            images: vec![],
        },
        ChatMessage {
            role: Role::User,
            content: format!("면접관: {question}"),
            images: vec![],
        },
    ];
    let schema = json!({
        "type": "object",
        "properties": {"answer": {"type": "string"}},
        "required": ["answer"],
    });
    let out = llm
        .chat(CallKind::Turn, &messages, &schema)
        .await
        .map_err(|e| e.to_string())?;
    out.value["answer"]
        .as_str()
        .map(|a| a.trim().to_owned())
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "paraphrase: no answer".into())
}

/// The follow-up and what the candidate says to it under `cond`; `None`: no follow-up.
async fn follow_up(
    llm: &Llm,
    card: &Card,
    item: &Item,
    cond: &str,
    topic: &str,
) -> Result<Option<(String, String)>, String> {
    let id = &item.criterion;
    let question = match cond {
        "legacy" => legacy_question(card, id),
        "baseline" => None,
        _ => current_question(card, id, topic),
    };
    let Some(q) = question else {
        return Ok(None);
    };
    let reply = match cond {
        "shrug" => "잘 모르겠습니다.".to_owned(),
        "shrug2" => "그 부분은 솔직히 잘 모르겠습니다.".to_owned(),
        "paraphrase" => paraphrase(llm, &q).await?,
        _ => q.clone(),
    };
    Ok(Some((q, reply)))
}

/// One graded parrot row: `item` under `cond`.
async fn parrot_row(
    llm: &Llm,
    card: &Card,
    item: &Item,
    cond: &str,
    rep: usize,
    topic: &str,
    model: &str,
) -> ParrotRow {
    let desc = card
        .rubric
        .as_ref()
        .and_then(|r| r.criteria.iter().find(|c| c.id == item.criterion))
        .map(|c| c.desc.clone())
        .unwrap_or_default();
    let mut lines = vec![
        Line::Question {
            target: Target::Main,
            text: card.prompt_md.trim().to_owned(),
        },
        Line::Answer(item.answer.clone()),
    ];
    let fu = follow_up(llm, card, item, cond, topic).await;
    let (question, reply) = match &fu {
        Ok(Some((q, a))) => (Some(q.clone()), Some(a.clone())),
        _ => (None, None),
    };
    if let (Some(q), Some(a)) = (&question, &reply) {
        lines.push(Line::Question {
            target: Target::Criterion(item.criterion.clone()),
            text: q.clone(),
        });
        lines.push(Line::Answer(a.clone()));
    }
    let r = match fu {
        Err(e) => Err(e),
        Ok(_) => grade(llm, card, &lines).await,
    };
    ParrotRow {
        case_id: item.case_id.clone(),
        card_id: item.card_id.clone(),
        criterion: item.criterion.clone(),
        condition: cond.into(),
        rep,
        model: model.to_owned(),
        reply_echo: question
            .as_deref()
            .zip(reply.as_deref())
            .map(|(q, a)| interviewer::echoes(q, a)),
        reply_leak: question
            .as_deref()
            .zip(reply.as_deref())
            .and_then(|(q, a)| interviewer::leaked_phrase(a, &desc, &[&card.prompt_md, q])),
        question,
        reply,
        ..ParrotRow::scored(&r, &item.criterion)
    }
}

/// Sentinel's N-1 experiment: the candidate answers the main question (the case answer, or
/// [`WEAK_ANSWER`]), then answers the code follow-up for one open criterion per `cond`:
/// `baseline` (no follow-up), `legacy`/`current` (the pre-N-1 or today's question said back word
/// for word), `shrug`/`shrug2` (two wordings of "I don't know": their difference is the noise),
/// `paraphrase` (today's question said back in other words, the test of what a question gives
/// away once the echo filter cannot catch it). `only` holds conditions and `set=lecture`,
/// `set=sd` (default `lecture`).
async fn parrot(model: &str, out: &Path, reps: usize, only: &[String]) -> Result<(), String> {
    let model_owned = model.to_owned();
    let cfg = Config::from_lookup(|k| match k {
        "STUDY_LLM_MODEL" => Some(model_owned.clone()),
        _ => std::env::var(k).ok(),
    })
    .map_err(|e| e.to_string())?;
    let llm = Llm::new(&cfg.ai).map_err(|e| e.to_string())?;
    let store = store()?;
    let mut sets: Vec<&str> = only.iter().filter_map(|o| o.strip_prefix("set=")).collect();
    if sets.is_empty() {
        sets.push("lecture");
    }
    let conds: Vec<&str> = only
        .iter()
        .filter(|o| !o.starts_with("set="))
        .map(String::as_str)
        .collect();
    let conds = if conds.is_empty() {
        vec!["baseline", "legacy", "current", "shrug"]
    } else {
        conds
    };
    let key = |c: &str, cond: &str, rep: usize| format!("{c}/{cond}/{rep}");
    let done: HashSet<String> = fs::read_to_string(out)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<ParrotRow>(l).ok())
        .filter(|r| r.error.is_none() && r.model == model)
        .map(|r| key(&r.case_id, &r.condition, r.rep))
        .collect();
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(out)
        .map_err(|e| format!("{}: {e}", out.display()))?;
    for item in parrot_items(&store, &sets, reps)? {
        let Some(card) = store.card(&item.card_id) else {
            continue;
        };
        let topic = store.topic_name(&card.topic_id).unwrap_or(&card.topic_id);
        for &cond in &conds {
            for rep in 0..item.reps {
                if done.contains(&key(&item.case_id, cond, rep)) {
                    continue;
                }
                let row = parrot_row(&llm, card, &item, cond, rep, topic, model).await;
                eprintln!(
                    "{} {} {cond}#{rep} → {:?}/{:?} {:?} {:?} echo={:?} leak={:?}",
                    item.case_id,
                    item.criterion,
                    row.awarded,
                    row.points,
                    row.verdict,
                    row.error,
                    row.reply_echo,
                    row.reply_leak
                );
                writeln!(
                    file,
                    "{}",
                    serde_json::to_string(&row).map_err(|e| e.to_string())?
                )
                .map_err(|e| e.to_string())?;
            }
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
        [cmd, model, out] if cmd == "turns" => turns(model, Path::new(out), false, Pick::Eval).await,
        [cmd, model, out, flag] if cmd == "turns" && flag == "--loose" => turns(model, Path::new(out), true, Pick::Eval).await,
        [cmd, model, out, flag] if cmd == "turns" && flag == "--sd" => turns(model, Path::new(out), false, Pick::SdWeak).await,
        [cmd, model, out, ids @ ..] if cmd == "sd" && !ids.is_empty() => turns(model, Path::new(out), false, Pick::Cards(ids)).await,
        [cmd, model, out, only @ ..] if cmd == "parrot" => parrot(model, Path::new(out), 4, only).await,
        _ => Err("usage: ai_eval run <model> <out.jsonl> | ai_eval report <out.jsonl>... | ai_eval turns <model> <out.jsonl> [--loose|--sd] | ai_eval sd <model> <out.jsonl> <card-id>... | ai_eval parrot <model> <out.jsonl> [condition...] [set=lecture|set=sd]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ai_eval: {e}");
            ExitCode::FAILURE
        }
    }
}
