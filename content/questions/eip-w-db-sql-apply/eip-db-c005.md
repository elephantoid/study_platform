---
id: eip-db-c005
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.1
reviewTarget:
  cardId: eip-db-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DML 의 네 명령은 무엇이며, 각각의 기본 문법은 어떻게 되는가?

## 해설

**DML(Data Manipulation Language)** 은 테이블 안의 **데이터(행)** 를 다룬다. 구조를 다루는 DDL 과 구분된다.

| 명령 | 문법 | 메모 |
|---|---|---|
| SELECT | `SELECT 열 FROM 테이블 WHERE 조건` | 조회 |
| INSERT | `INSERT INTO 테이블(열…) VALUES (값…)` | 삽입. `INSERT INTO … SELECT …` 로 여러 행을 넣을 수 있다 |
| UPDATE | `UPDATE 테이블 SET 열 = 값 WHERE 조건` | 수정. **WHERE 를 빠뜨리면 모든 행이 바뀐다** |
| DELETE | `DELETE FROM 테이블 WHERE 조건` | 행 삭제. 테이블 구조는 남는다 |

- DML 은 트랜잭션 안에서 실행되므로, 트랜잭션을 지원하는 테이블이면 `COMMIT` 전까지 `ROLLBACK` 으로 되돌릴 수 있다.
- `DELETE`(DML, 행 단위, 롤백 가능)와 `TRUNCATE`(DDL, 전체 비우기, 오라클·MySQL 에서는 롤백 불가), `DROP`(DDL, 구조째 삭제)을 구분해야 한다.
- 키워드 짝을 섞지 않는다: `INSERT INTO … VALUES`, `UPDATE … SET`, `DELETE FROM`.
