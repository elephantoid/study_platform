---
id: eip-db-q016
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.5
choices:
- TOO_MANY_ROWS
- NO_DATA_FOUND
- ZERO_DIVIDE
- DUP_VAL_ON_INDEX
answerIndex: 1
reviewTarget:
  cardId: eip-db-c009
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

PL/SQL 에서 단일 행 조회용 SELECT … INTO 문(BULK COLLECT 아님)의 결과가 한 행도 없을 때 발생하는 예외는?

## 해설

정답: ②

- ① 결과가 두 행 이상일 때 발생한다.
- ② 정답. 결과가 0행이면 NO_DATA_FOUND 다.
- ③ 0으로 나눌 때 발생한다.
- ④ 유일 인덱스에 중복 값을 넣을 때 발생한다.
