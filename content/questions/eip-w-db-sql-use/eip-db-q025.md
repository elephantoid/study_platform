---
id: eip-db-q025
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.4
choices:
- 전화가 NULL 인 행을 모두 찾는다
- NULL 과의 비교 결과는 UNKNOWN 이므로 어떤 행도 고르지 않는다
- 전화가 빈 문자열인 행만 찾는다
- 전화가 NULL 이 아닌 행을 모두 찾는다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c013
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DBMS 가 `WHERE 전화 = NULL` 비교를 허용한다고 할 때, 이 조건의 결과로 옳은 것은?

## 해설

정답: ②

- ① NULL 을 찾으려면 `IS NULL` 을 써야 한다.
- ② 정답. `= NULL` 은 참이 아닌 UNKNOWN 이 되어 WHERE 를 통과하는 행이 없다.
- ③ 표준 SQL 에서 NULL 과 빈 문자열은 다르다(오라클은 빈 문자열을 NULL 로 취급한다). 어느 쪽이든 이 조건은 아무 행도 고르지 않는다.
- ④ NULL 과의 비교는 참도 거짓도 아닌 UNKNOWN 이므로 어떤 행도 고르지 않는다.
