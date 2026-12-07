---
id: eip-db-q064
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.3
choices:
- UNDO
- REDO
- ROLLBACK
- CHECKPOINT
answerIndex: 1
reviewTarget:
  cardId: eip-db-c036
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

장애 복구 시 로그를 이용해 커밋된 트랜잭션의 변경을 다시 반영하는 연산은?

## 해설

정답: ②

- ① 커밋되지 않은 변경을 취소하는 연산이다.
- ② 정답. 커밋된 변경을 다시 적용한다.
- ③ 트랜잭션 취소 명령이다. 복구 시에는 UNDO 로 수행된다.
- ④ 복구 범위를 줄이기 위해 찍는 기준점이다.
