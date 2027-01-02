//! N-1 regression: a question the code writes (no model candidate, no card follow-up) must not
//! give away any criterion of the rubric. Over every real card with a rubric, each code question
//! is checked against every criterion `desc`: a shared run of [`LEAK_NGRAM_CHARS`] letters that
//! the candidate does not already see in the main question or the topic name fails the test.

use std::path::{Path, PathBuf};

use study_server::ai::interviewer::{
    self, Coverage, LEAK_NGRAM_CHARS, Status, Target, leaked_phrase,
};
use study_server::content::model::Card;
use study_server::content::{self, Store};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn store() -> Store {
    let r = repo();
    content::load(
        &r.join("content"),
        &r.join("pipeline/manifests/videos.json"),
    )
    .unwrap()
}

/// Coverage where `open` is `missing` and every other criterion `covered`; `None`: all covered.
fn coverage(card: &Card, open: Option<&str>) -> Coverage {
    let criteria = card.rubric.as_ref().unwrap().criteria.iter();
    Coverage {
        criteria: criteria
            .map(|c| {
                let s = if open == Some(c.id.as_str()) {
                    Status::Missing
                } else {
                    Status::Covered
                };
                (c.id.clone(), s)
            })
            .collect(),
        ..Coverage::default()
    }
}

#[test]
fn code_questions_give_away_no_criterion() {
    let store = store();
    let mut checked = 0;
    let mut leaks = Vec::new();
    for card in store.cards().iter().filter(|c| c.rubric.is_some()) {
        // Without card follow-ups every question below the minimum is a code question.
        let card = Card {
            follow_ups: None,
            ..card.clone()
        };
        let topic = store.topic_name(&card.topic_id).unwrap_or(&card.topic_id);
        let criteria = &card.rubric.as_ref().unwrap().criteria;
        let other = |id: &str| {
            criteria
                .iter()
                .find(|c| c.id != id)
                .map(|c| Target::Criterion(c.id.clone()))
        };
        let mut cases: Vec<(Coverage, Vec<Target>)> = vec![(coverage(&card, None), vec![])];
        for c in criteria {
            cases.push((coverage(&card, Some(&c.id)), vec![]));
            // The second code question of a run.
            cases.push((
                coverage(&card, Some(&c.id)),
                other(&c.id).into_iter().collect(),
            ));
        }
        for (cov, asked) in cases {
            let Some(next) = interviewer::select_next(&card, &cov, &asked, topic) else {
                continue;
            };
            assert!(!next.from_model, "{}: no candidates were given", card.id);
            checked += 1;
            let leak = criteria.iter().find_map(|c| {
                leaked_phrase(&next.question, &c.desc, &[&card.prompt_md, topic])
                    .map(|g| format!("{} {}: {:?} repeats {g:?}", card.id, c.id, next.question))
            });
            leaks.extend(leak);
        }
    }
    assert!(checked > 100, "only {checked} code questions were built");
    assert!(
        leaks.is_empty(),
        "{} of {checked} code questions repeat a {LEAK_NGRAM_CHARS}-letter run of a criterion:\n{}",
        leaks.len(),
        leaks.join("\n")
    );
}

/// The check itself: a question that reads the criterion out is caught, one that only names the
/// topic is not.
#[test]
fn leaked_phrase_catches_a_read_out_criterion() {
    let desc = "TTL 만료 시점을 설명한다";
    assert!(
        leaked_phrase(
            "이 부분을 더 듣고 싶습니다. TTL 만료 시점을 설명해 주시겠어요?",
            desc,
            &[]
        )
        .is_some()
    );
    assert!(
        leaked_phrase("TTL만료는요?", desc, &[]).is_some(),
        "spacing does not hide it"
    );
    assert_eq!(
        leaked_phrase("시스템 디자인 측면을 더 설명해 주시겠어요?", desc, &[]),
        None
    );
    // A run the main question already shows is no leak.
    assert_eq!(
        leaked_phrase("TTL 만료 는요?", desc, &["TTL 만료 를 쓰는 캐시"]),
        None
    );
}

/// A model candidate that reads a criterion out is dropped (gemma4:12b did it for 12 of 50
/// questions); one that only shares a term with it is kept.
#[test]
fn model_questions_that_read_a_criterion_out_are_dropped() {
    let store = store();
    let card = store.card("cs329z-2026au-l01-q02").unwrap();
    let c2 = &card.rubric.as_ref().unwrap().criteria[1];
    let j: interviewer::TurnJudgment = serde_json::from_value(serde_json::json!({
        "coverage": [],
        "pitfallsHit": [],
        "candidates": [
            {"target": "criterion:c2", "questionKo": c2.desc},
            {"target": "criterion:c1", "questionKo": "그 방식이 새 과제에서도 통한다고 볼 근거는 무엇인가요?"},
        ],
    }))
    .unwrap();
    let cov = interviewer::verify_turn(card, "답", &j);
    assert!(
        !cov.candidates.contains_key(&Target::Criterion("c2".into())),
        "{cov:?}"
    );
    assert!(
        cov.candidates.contains_key(&Target::Criterion("c1".into())),
        "{cov:?}"
    );
}

/// What counts as saying the question back.
#[test]
fn echoes_are_answers_that_add_nothing() {
    let q = "앞 답에서 다루지 않은 부분이 있습니다. 도구 호출과 MCP 측면을 더 설명해 주시겠어요?";
    assert!(interviewer::echoes(q, q));
    assert!(
        interviewer::echoes(q, "도구 호출과 MCP 측면을 더 설명해"),
        "a part of it"
    );
    assert!(
        interviewer::echoes(q, "도구호출과 mcp 측면을, 더 설명해 주시겠어요"),
        "spacing and case"
    );
    assert!(!interviewer::echoes(
        q,
        "도구 호출과 MCP 측면에서는 서버가 도구 목록을 먼저 알린다는 점입니다"
    ));
    assert!(!interviewer::echoes(q, "잘 모르겠습니다."));
}
