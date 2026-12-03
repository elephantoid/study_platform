---
id: eip-db-c003
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.3
reviewTarget:
  cardId: eip-db-c004
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

사용자 정의 함수(UDF)와 저장 프로시저는 어떻게 다른가?

## 해설

둘 다 DB 에 저장해 이름으로 부르는 절차형 SQL 이다. 차이는 **반환값과 호출 위치**에 있다. 아래 표는 교재 기준의 일반적인 구분이며, 세부 규칙은 DBMS 마다 다르다(예: PostgreSQL 은 여러 행을 돌려주는 함수도 있다).

| 구분 | 사용자 정의 함수 | 저장 프로시저 |
|---|---|---|
| 반환 | `RETURN` 으로 **값 하나를 반드시** 돌려준다 | 반환값이 없어도 된다. OUT 파라미터로 여러 값을 내보낼 수 있다 |
| 호출 | SQL 문 안에서 식처럼 쓴다 (`SELECT f(x) FROM t`) | `CALL`·`EXECUTE` 로 단독 호출한다 |
| 용도 | 계산·변환 (세율 계산, 문자열 가공) | 업무 절차 묶음 (여러 테이블 갱신, 트랜잭션 제어) |
| 제약 | 보통 데이터를 바꾸는 DML·트랜잭션 제어를 쓸 수 없다(SQL 안에서 불리므로) | DML·TCL 을 쓸 수 있다 |

세 객체를 비교해 기억하면 좋다. 프로시저는 "호출해서 실행", 함수는 "호출해서 값을 받음", 트리거는 "이벤트로 자동 실행"이다.
