---
id: eip-db-c010
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.1
reviewTarget:
  cardId: eip-db-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DDL 의 주요 명령(CREATE·ALTER·DROP·TRUNCATE)은 무엇을 하며, 제약조건은 어떻게 선언하는가?

## 해설

**DDL(Data Definition Language)** 은 스키마·테이블·뷰·인덱스 같은 **구조**를 정의한다. 오라클·MySQL 등에서는 DDL 을 실행하면 암묵적으로 커밋된다(PostgreSQL 은 트랜잭션 안의 DDL 을 롤백할 수 있다).

| 명령 | 하는 일 | 예 |
|---|---|---|
| CREATE | 객체 생성 | `CREATE TABLE 학생 (학번 INT PRIMARY KEY, 이름 VARCHAR(20) NOT NULL);` |
| ALTER | 구조 변경 | `ALTER TABLE 학생 ADD 학년 INT;` / `DROP COLUMN` / `MODIFY` |
| DROP | 객체 삭제 (구조째) | `DROP TABLE 학생 CASCADE;` |
| TRUNCATE | 모든 행을 지우고 구조는 남김 | `TRUNCATE TABLE 학생;` |

- **제약조건**: `PRIMARY KEY`(NOT NULL + UNIQUE), `UNIQUE`, `NOT NULL`, `CHECK (학년 BETWEEN 1 AND 4)`, `FOREIGN KEY (학과코드) REFERENCES 학과(코드)`. `DEFAULT` 는 값을 생략할 때 채울 기본값으로, 입력값을 검사하는 제약은 아니다.
- **참조 동작**: `ON DELETE CASCADE`(부모가 지워지면 자식도), `SET NULL`, `SET DEFAULT`, `RESTRICT`·`NO ACTION`(참조하는 자식이 있으면 거부).
- **DROP 옵션**: `CASCADE` 는 이 객체에 종속된 객체(뷰, 이 테이블을 참조하는 외래키 제약 등)까지 함께 지우고, `RESTRICT` 는 종속 객체가 있으면 삭제를 거부한다. 세부 동작은 DBMS 마다 다르다.
