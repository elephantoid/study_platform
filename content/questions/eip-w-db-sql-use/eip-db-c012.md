---
id: eip-db-c012
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.3
reviewTarget:
  cardId: eip-db-c013
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

트랜잭션의 ACID 특성과 상태 변화, COMMIT·ROLLBACK·SAVEPOINT 는 무엇인가?

## 해설

**트랜잭션**은 DB 에 대한 연산을 하나로 묶은 **논리적 작업 단위**다(조회만 하는 읽기 전용 트랜잭션도 있다). 계좌 이체(출금 + 입금)처럼 전부 되거나 전부 안 돼야 하는 묶음이다.

| 특성 | 뜻 | 보장 수단 |
|---|---|---|
| 원자성 Atomicity | 전부 반영되거나 전부 취소된다(All or Nothing) | 회복(로그, ROLLBACK) |
| 일관성 Consistency | 실행 전후 모두 무결성 제약을 만족한다 | 제약조건, 무결성 검사 |
| 독립성 Isolation | 동시에 실행돼도 서로의 중간 결과를 보지 않는다 | 병행 제어(로킹 등) |
| 지속성 Durability | 커밋된 결과는 장애가 나도 남는다 | 로그, 회복 기법 |

- **상태**: 활동(Active) → 부분 완료(Partially Committed, 마지막 연산 실행 후) → 완료(Committed). 실패하면 실패(Failed) → 철회(Aborted)로 간다.
- **TCL**: `COMMIT`(확정), `ROLLBACK`(취소), `SAVEPOINT 이름`(중간 저장점, `ROLLBACK TO 이름` 으로 그 지점까지만 되돌린다).
