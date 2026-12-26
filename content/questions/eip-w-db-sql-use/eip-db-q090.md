---
id: eip-db-q090
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.3
choices:
- 트랜잭션은 데이터베이스의 제약 조건을 무시하고 실행된다.
- 트랜잭션의 작업은 모두 수행되거나 모두 수행되지 않아야 한다.
- 트랜잭션의 결과는 커밋 후에도 장애가 발생하면 반드시 취소된다.
- 동시에 실행되는 트랜잭션은 서로의 중간 결과를 항상 볼 수 있다.
answerIndex: 1
reviewTarget:
  cardId: eip-db-c012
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

트랜잭션의 원자성(Atomicity)을 가장 잘 설명한 것은?

## 해설

정답: ②

- ① 일관성은 트랜잭션 전후에 데이터베이스의 제약 조건이 유지되도록 한다.
- ② 정답. 원자성은 트랜잭션을 하나의 작업 단위로 보고 전부 반영하거나 전부 취소하는 성질이다.
- ③ 내구성은 커밋된 결과가 장애 후에도 보존되는 성질이므로 설명이 반대다.
- ④ 격리성은 동시 트랜잭션의 중간 결과가 부적절하게 노출되지 않도록 한다.
