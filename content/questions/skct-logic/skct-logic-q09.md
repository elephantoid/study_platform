---
id: skct-logic-q09
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: advanced
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.1.2
choices:
- 재택근무 일지를 제출한 직원이면 원격 접속 계정을 발급받는다.
- 재택근무 일지를 제출하지 않은 직원이면 원격 접속 계정을 발급받지 않았다.
- 재택근무를 신청한 직원이면 원격 접속 계정을 발급받는다.
- 재택근무 일지를 제출한 직원이면 재택근무를 신청했다.
- 원격 접속 계정을 발급받지 않은 직원이면 재택근무 일지를 제출하지 않는다.
answerIndex: 1
reviewTarget:
  cardId: skct-logic-c03
status: draft
generation:
  by: codex
  model: gpt-6-luna + claude-opus-5-5
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '1차 Gemini(gemini-4-carbon) 검수 pass: P0 0·P1 0·P2 1 — 반영'
  - Gemini 주간 한도(429, 2026-12-17)로 재검수는 코디네이터 지시에 따라 Claude Sonnet(claude-sonnet-5-5,
    effort high)이 했다. 초안 계열(OpenAI)과는 다르지만, 수정한 Claude Opus 와 같은 벤더다
  - Sonnet 재검수 pass, 남은 P2 일부 반영(재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음 전제만으로는 결론을 이끌 수 없다. 제시된 전제와 연결해 결론을 도출하기 위해 추가할 전제로 가장 적절한 것은 무엇인가?

전제:
- 재택근무를 신청한 직원이면 보안 점검을 완료한다.
- 보안 점검을 완료한 직원이면 원격 접속 계정을 발급받는다.

결론: 재택근무를 신청한 직원이면 재택근무 일지를 제출한다.

## 해설

정답: ②
기존 전제를 연결하면 재택근무 신청 → 보안 점검 완료 → 원격 접속 계정 발급이다. 여기에 ‘일지 미제출 → 계정 미발급’을 더하면, 그 대우인 계정 발급 → 일지 제출이 연쇄를 이어 결론까지 간다.

- ① 일지 제출에서 계정 발급으로 향하는 조건이라 결론에 필요한 방향과 반대다. 계정 발급만으로 일지 제출을 보장하지 않는다.
- ② 대우가 ‘계정 발급 → 일지 제출’이므로 기존 연쇄에 이어져 결론이 도출된다.
- ③ 기존 전제에서 이미 도출되는 내용이다. 일지 제출을 보장하는 연결 조건은 추가되지 않는다.
- ④ 일지 제출에서 신청으로 거슬러 올라가는 조건은 신청하면 제출한다는 결론을 보장하지 않는다.
- ⑤ 오답. ‘계정 미발급 → 일지 미제출’의 대우는 ‘일지 제출 → 계정 발급’으로, 결론에 필요한 ‘계정 발급 → 일지 제출’과 방향이 반대다.
