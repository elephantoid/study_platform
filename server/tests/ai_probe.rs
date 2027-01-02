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

/// A choice or a single term taken from the question is the candidate's pick, not an echo
/// (m-5).
#[test]
fn a_pick_from_the_question_is_not_an_echo() {
    let q = "배치 정규화와 레이어 정규화 중 무엇을 쓰시겠습니까?";
    assert!(!interviewer::echoes(q, "레이어 정규화"));
    assert!(!interviewer::echoes(q, "레이어 정규화."));
    let q = "batch normalization과 layer normalization 중 무엇을 쓰시겠습니까?";
    assert!(!interviewer::echoes(q, "layer normalization"));
    let q = "A와 B 중 무엇을 고르겠습니까?";
    assert!(!interviewer::echoes(q, "B"));
    assert!(!interviewer::echoes(q, "B입니다"));
    // The whole question said back still is one.
    assert!(interviewer::echoes(q, q));
}

/// A word put in front of the copy does not make it an answer (m-6).
#[test]
fn filler_in_front_does_not_hide_an_echo() {
    let q = "앞 답에서 다루지 않은 부분이 있습니다. 도구 호출과 MCP 측면을 더 설명해 주시겠어요?";
    assert!(interviewer::echoes(
        q,
        "네, 도구 호출과 MCP 측면을 더 설명해 주시겠어요"
    ));
    assert!(interviewer::echoes(q, &format!("음 {q}")));
    assert!(interviewer::echoes(q, &format!("아 네, {q}")));
    // An answer of its own is still one.
    assert!(!interviewer::echoes(
        q,
        "네, 서버가 도구 목록을 먼저 알립니다"
    ));
}

/// `다시 묻겠습니다.` and a part of the main question is not a follow-up (m-7); a follow-up
/// that names a term of the main question is.
#[test]
fn the_main_question_said_again_is_not_a_follow_up() {
    let store = store();
    let card = store.card("cme295-2025au-l01-q07").unwrap();
    assert!(!interviewer::usable_question(
        card,
        "다시 묻겠습니다. self-attention이 RNN의 순차 처리와 어떻게 다른지 설명해 주세요."
    ));
    assert!(!interviewer::usable_question(
        card,
        "다시 묻겠습니다. query, key, value가 각각 어떤 역할을 하는지 말하세요."
    ));
    let card = store.card("cme295-2025au-l01-q03").unwrap();
    // A real gemma4:12b follow-up: 16 of its 35 letters are from the main question.
    assert!(interviewer::usable_question(
        card,
        "character-level 방식이 가지는 구체적인 장점과 단점은 무엇인가요?"
    ));
}

/// A model question that says a criterion again in under 12 letters in a row is still a
/// read-out when the run is a phrase (m-8); a shared term is not. All four are real gemma4:12b
/// questions the 12-letter rule let through.
#[test]
fn a_criterion_phrase_read_out_is_not_a_question() {
    let store = store();
    let usable = |id: &str, q: &str| interviewer::usable_question(store.card(id).unwrap(), q);
    assert!(!usable(
        "cme295-2025au-l01-q10",
        "QK^T 결과 행렬의 각 행이 query와 key 사이의 유사도 점수라는 점을 설명하셨는데, 이 점수들이 \
         실제 Value 행렬과 결합될 때 어떤 연산을 통해 최종 결과가 도출되는지 단계별로 설명해 주세요."
    ));
    assert!(!usable(
        "cs329z-2026au-l01-q08",
        "컨텍스트 압축 시 모델이 무엇을 기억할지 스스로 판단하게 하는 '의미 메모리' 방식이 가진 \
         구체적인 위험성은 무엇인가요?"
    ));
    assert!(usable(
        "cme295-2025au-l01-q04",
        "의미가 유사한 토큰들이 one-hot 인코딩 체계에서는 어떻게 취급되는지 말씀해 주세요."
    ));
    assert!(usable(
        "cme295-2025au-l01-q05",
        "Word2vec에서 CBOW와 skip-gram 모델의 구조적 차이는 무엇인가요?"
    ));
}

/// The candidate's words as the grader sees them, after one question.
fn own_after(q: &str, a: &str) -> String {
    interviewer::answers_text(&[
        interviewer::Line::Question {
            target: Target::Main,
            text: q.into(),
        },
        interviewer::Line::Answer(a.into()),
    ])
}

/// Picking one option of an either/or question, with the option four words or more and an
/// ending of its own, is an answer (Sentinel PR #113 follow-up 1: the 3-letter allowance took
/// the ending `합니다` as filler).
#[test]
fn an_option_picked_with_its_ending_is_an_answer() {
    let q = "동기 호출로 처리하나요, 아니면 메시지 큐를 통한 비동기 처리로 하나요?";
    assert!(!interviewer::echoes(
        q,
        "메시지 큐를 통한 비동기 처리로 합니다"
    ));
    assert!(!interviewer::echoes(q, "메시지 큐를 통한 비동기 처리"));
    let q = "모델이 스스로 정하나요, 아니면 사람이 규칙으로 미리 정해 두나요?";
    assert!(!interviewer::echoes(q, "사람이 규칙으로 미리 정해 둡니다"));
    assert!(!interviewer::echoes(q, "사람이 규칙으로 미리 정해 두나요"));
    // Filler and the question said back, options and all, still is an echo.
    assert!(interviewer::echoes(q, &format!("네, {q}")));
    assert!(interviewer::echoes(q, q));
}

/// Words in front of the question said back do not make it an answer (m-6, follow-up 2):
/// filler of any length leaves an echo, words of the candidate's own stay and the copy goes.
#[test]
fn the_question_said_back_is_cut_whatever_comes_before() {
    let q = "요청률이 일정하지 않다면 오류 예산 계산이 어떻게 달라지나요?";
    assert!(interviewer::echoes(q, &format!("네 맞습니다. {q}")));
    assert!(interviewer::echoes(
        q,
        &format!("네, 알겠습니다. 그러니까 {q}")
    ));
    assert_eq!(own_after(q, &format!("제 생각에는 {q}")), "제 생각에는");
    let q = "앞 답에서 다루지 않은 부분이 있습니다. 도구 호출과 MCP 측면을 더 설명해 주시겠어요?";
    // Said back, then answered: the answer stays, the copy goes.
    let a = own_after(
        q,
        "도구 호출과 MCP 측면을 더 설명해 주시겠어요? 서버가 도구 목록을 먼저 알립니다.",
    );
    assert_eq!(a, "서버가 도구 목록을 먼저 알립니다.");
    // An answer that starts with a phrase of the question keeps it.
    let a = "도구 호출과 MCP 측면에서는 서버가 도구 목록을 먼저 알린다는 점입니다";
    assert_eq!(own_after(q, a), a);
}

/// The nine borderline probes Sentinel listed for PR #113 (table B) stay rewritten: each phrase
/// pointed at its criterion's answer (`정렬 신호` → run the tests as reward).
#[test]
fn borderline_probes_stay_rewritten() {
    let store = store();
    let hints = [
        ("io-llm-q04", "c2", "정렬 신호"),
        ("io-mlsd-q02", "c1", "결과 자체를 믿"),
        ("io-mlops-q01", "c5", "점검할 것은 없을까요"),
        ("io-sd-q08", "c5", "일정하지 않다면"),
        ("io-mlsd-q07", "c4", "탐지 성능 말고"),
        ("io-sd-q12", "c3", "조회와 삭제에"),
        ("io-mlsd-q04", "c2", "차단된 거래"),
        ("io-sd-q11", "c1", "어디서 하는 게 맞"),
        ("cme295-2025au-l01-q11", "c2", "따로 있나요"),
    ];
    for (card, id, hint) in hints {
        let c = store.card(card).unwrap();
        let probe = c
            .rubric
            .as_ref()
            .unwrap()
            .criteria
            .iter()
            .find(|c| c.id == id)
            .unwrap();
        let probe = probe.probe_ko.as_deref().unwrap_or_default();
        assert!(!probe.is_empty(), "{card} {id}: no probeKo");
        assert!(!probe.contains(hint), "{card} {id}: {probe}");
    }
}

/// Every criterion of `card` missing, no model candidates.
fn all_missing(card: &Card) -> Coverage {
    Coverage {
        criteria: card
            .rubric
            .as_ref()
            .unwrap()
            .criteria
            .iter()
            .map(|c| (c.id.clone(), Status::Missing))
            .collect(),
        ..Coverage::default()
    }
}

/// A card with three follow-ups: once they are used up and a criterion is still missing, its
/// probeKo comes next, once, and the session stays within `MAX_FOLLOW_UPS` (SRE redeploy
/// b3c6a4e: the 96 system design probeKo were never asked).
#[test]
fn probe_ko_follows_the_card_follow_ups() {
    let store = store();
    let card = store.card("io-sd-q01").unwrap();
    let topic = store.topic_name(&card.topic_id).unwrap();
    let mut fixed: Vec<_> = card.follow_ups.iter().flatten().collect();
    fixed.sort_by_key(|f| f.order);
    let mut asked: Vec<Target> = fixed
        .iter()
        .map(|f| Target::FollowUp(f.id.clone()))
        .collect();
    assert_eq!(asked.len(), 3, "io-sd-q01 has three follow-ups");
    let cov = all_missing(card);
    let next = interviewer::select_next(card, &cov, &asked, topic)
        .expect("a probeKo after the follow-ups");
    // The largest missing criterion (c1, c2: 3 points; c1 first) in its probeKo words.
    assert_eq!(next.target, Target::Criterion("c1".into()));
    let c1 = &card.rubric.as_ref().unwrap().criteria[0];
    assert_eq!(Some(next.question.as_str()), c1.probe_ko.as_deref());
    assert!(!next.from_model);
    // Once: after it, nothing more, and never past MAX_FOLLOW_UPS.
    asked.push(next.target);
    assert_eq!(asked.len(), interviewer::MAX_FOLLOW_UPS);
    assert_eq!(interviewer::select_next(card, &cov, &asked, topic), None);
    // Not when something else was asked after the last follow-up, and not with all covered.
    let mut other: Vec<Target> = fixed
        .iter()
        .map(|f| Target::FollowUp(f.id.clone()))
        .collect();
    other.push(Target::Criterion("c2".into()));
    assert_eq!(interviewer::select_next(card, &cov, &other, topic), None);
    let done = coverage(card, None);
    let fixed_only: Vec<Target> = fixed
        .iter()
        .map(|f| Target::FollowUp(f.id.clone()))
        .collect();
    assert_eq!(
        interviewer::select_next(card, &done, &fixed_only, topic),
        None
    );
}
