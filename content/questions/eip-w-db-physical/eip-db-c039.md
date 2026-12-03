---
id: eip-db-c039
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.3.1
reviewTarget:
  cardId: eip-db-c040
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터베이스 무결성의 종류(개체·참조·도메인·사용자 정의·키)는 무엇인가?

## 해설

**무결성**은 DB 에 저장된 데이터가 정확하고 일관되며 유효한 상태를 뜻한다. DBMS 는 제약조건으로 이를 강제한다.

| 무결성 | 규칙 | SQL 로 구현 |
|---|---|---|
| **개체** 무결성 | 기본키는 NULL 일 수 없고 중복될 수 없다 | `PRIMARY KEY` |
| **참조** 무결성 | 외래키 값은 참조하는 테이블의 기본키(또는 유일키) 값이거나 NULL 이다 | `FOREIGN KEY … REFERENCES` |
| **도메인** 무결성 | 속성값은 정의된 도메인(타입·범위·형식)에 속해야 한다 | 데이터 타입, `CHECK` |
| **사용자 정의** 무결성 | 업무 규칙을 지켜야 한다 | `CHECK`, 트리거 |
| 키 무결성 | 각 릴레이션에는 키가 하나 이상 있어야 한다 | `PRIMARY KEY` 로 키를 명시 |
| 고유 무결성 | 고유하도록 지정한 속성(조합)의 값은 중복될 수 없다 | `UNIQUE` |
| NULL 무결성 | 지정한 속성은 NULL 일 수 없다 | `NOT NULL` |

무결성을 DB 제약으로 걸면 모든 응용이 같은 규칙을 따른다. 응용 코드에만 두면 우회 경로가 생긴다.
