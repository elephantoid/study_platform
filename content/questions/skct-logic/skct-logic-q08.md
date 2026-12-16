---
id: skct-logic-q08
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.1.2
choices:
- 출장 일정을 등록했지만 출장 승인을 받지 않은 직원이 있다.
- 예산 검토를 마쳤지만 출장 승인을 받지 않은 직원이 있다.
- 팀장 결재를 요청했지만 예산 검토를 마치지 않은 직원이 있다.
- 출장 승인을 받았지만 팀장 결재를 요청하지 않은 직원이 있다.
- 출장 승인을 받지 않았고 출장 일정도 등록하지 않은 직원이 있다.
answerIndex: 3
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
  - '1차 Gemini(gemini-4-carbon) 검수 fail: P0 1·P1 0·P2 0 — 반영'
  - Gemini 주간 한도(429, 2026-12-17)로 재검수는 코디네이터 지시에 따라 Claude Sonnet(claude-sonnet-5-5,
    effort high)이 했다. 초안 계열(OpenAI)과는 다르지만, 수정한 Claude Opus 와 같은 벤더다
  - Sonnet 재검수 pass, 남은 P2 일부 반영(재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음 전제가 모두 참일 때, 반드시 거짓인 것은 무엇인가?

- 출장 승인을 받은 직원이면 예산 검토를 마친다.
- 예산 검토를 마친 직원이면 팀장 결재를 요청한다.
- 팀장 결재를 요청한 직원이면 출장 일정을 등록한다.
- 출장 일정을 등록하지 않은 직원이면 예산 검토를 마치지 않았다.

## 해설

정답: ④

전제를 이으면 출장 승인 → 예산 검토 → 팀장 결재 → 출장 일정 등록이다. 승인을 받은 직원은 반드시 결재를 요청하므로 ‘승인을 받았지만 결재를 요청하지 않은 직원’은 있을 수 없다. 나머지는 모두 전제와 함께 성립할 수 있는 경우가 있다. 넷째 전제는 둘째·셋째 전제의 대우 연쇄로 이미 나오는 내용이다.

- ① 오답. 승인 없이 검토·결재를 거쳐 일정을 등록한 직원은 전제에 어긋나지 않는다.
- ② 오답. 전제는 승인 → 검토 방향만 정하므로, 승인 없이 검토를 마친 직원도 가능하다.
- ③ 오답. 결재 요청이 검토를 전제로 하지는 않는다(검토 → 결재 방향만 있다).
- ④ 정답. 승인 → 검토 → 결재 연쇄와 정면으로 충돌한다.
- ⑤ 오답. 아무 단계도 밟지 않은 직원은 모든 전제를 만족한다.
