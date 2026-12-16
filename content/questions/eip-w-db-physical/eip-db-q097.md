---
id: eip-db-q097
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.1
choices:
- 범위 파티셔닝
- 목록 파티셔닝
- 라운드로빈 파티셔닝
- 해시 파티셔닝
answerIndex: 3
reviewTarget:
  cardId: eip-db-c034
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '2차 재검수: Gemini 1차 지적 반영본 확인 (Gemini 주간 한도로 코디네이터 결정에 따라 Sonnet)'
  at: '2026-12-17'
---

## 문제

고객번호처럼 값의 구간이나 목록으로 나누기 어려운 열을 파티션 키로 정하고, 키 값에 함수를 적용해 나온 값에 따라 행을 여러 파티션에 고르게 분산하려 한다. 알맞은 파티셔닝 방식은?

## 해설

정답: ④

- ① 범위 파티셔닝은 키 값의 구간에 따라 파티션을 나눈다.
- ② 목록 파티셔닝은 미리 지정한 값 목록에 따라 파티션을 나눈다.
- ③ 라운드로빈 방식은 행을 순서대로 파티션에 배분하며 키 값의 해시 결과를 기준으로 하지 않는다.
- ④ 정답. 해시 파티셔닝은 파티션 키에 해시 함수를 적용해 데이터를 분산한다.
