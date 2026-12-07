---
id: eip-db-q021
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
- 원자성
- 일관성
- 독립성
- 지속성
answerIndex: 3
reviewTarget:
  cardId: eip-db-c012
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

트랜잭션이 커밋되면 시스템에 장애가 나도 그 결과가 보존되어야 한다는 특성은?

## 해설

정답: ④

- ① 전부 반영되거나 전부 취소되어야 한다는 특성이다.
- ② 실행 전후로 무결성 제약을 만족해야 한다는 특성이다.
- ③ 동시에 실행되는 트랜잭션끼리 간섭하지 않아야 한다는 특성이다.
- ④ 정답. 지속성(Durability)이다.
