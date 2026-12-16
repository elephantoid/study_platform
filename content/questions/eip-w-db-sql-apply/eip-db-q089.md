---
id: eip-db-q089
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.4
choices:
- COUNT(열)은 해당 열의 NULL이 아닌 값의 수를 센다.
- SUM(열)은 해당 열의 NULL을 집계 대상에서 제외한다.
- AVG(열)은 해당 열의 NULL을 0으로 간주하여 평균을 계산한다.
- COUNT(*)는 NULL을 포함하여 행의 수를 센다.
answerIndex: 2
reviewTarget:
  cardId: eip-db-c008
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

그룹 함수에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ③

- ① 옳다. COUNT(열)은 그 열이 NULL인 행을 세지 않는다.
- ② 옳다. SUM(열)은 NULL 값을 합계에 포함하지 않는다.
- ③ 정답(옳지 않은 설명). AVG(열)은 NULL을 0으로 바꾸지 않고 집계 대상에서 제외한다.
- ④ 옳다. COUNT(*)는 행 자체를 세므로 열 값의 NULL 여부와 무관하다.
