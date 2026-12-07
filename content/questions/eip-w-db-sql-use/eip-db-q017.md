---
id: eip-db-q017
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.1
choices:
- DROP
- DELETE
- TRUNCATE
- ALTER
answerIndex: 2
reviewTarget:
  cardId: eip-db-c010
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

테이블의 구조는 남기고 모든 행만 빠르게 지우는 DDL 명령은?

## 해설

정답: ③

- ① DROP 은 테이블 구조까지 없앤다.
- ② DELETE 는 행을 지우는 DML 이다. 트랜잭션을 지원하는 테이블에서 커밋 전이면 롤백할 수 있다.
- ③ 정답. TRUNCATE 는 구조를 남기고 전체 행을 비우는 DDL 이다.
- ④ ALTER 는 구조를 바꾼다.
