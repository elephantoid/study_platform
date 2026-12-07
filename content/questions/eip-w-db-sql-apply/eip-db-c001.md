---
id: eip-db-c001
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.1
reviewTarget:
  cardId: eip-db-c002
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

트리거(trigger)는 무엇이고, 언제 쓰며 무엇을 조심해야 하는가?

## 해설

**트리거**는 테이블에 특정 이벤트(INSERT·UPDATE·DELETE)가 일어날 때 DBMS 가 **자동으로 실행**하는 절차형 SQL 이다(오라클처럼 DDL·로그온에 반응하는 시스템 트리거를 지원하는 DBMS 도 있다). 사용자가 직접 호출하지 않는다는 점이 프로시저와 다르다.

- **실행 시점**: `BEFORE`(변경 전, 입력값 검증·보정)와 `AFTER`(변경 후, 감사 로그·연쇄 갱신)가 있다. 뷰에는 `INSTEAD OF` 트리거를 단다.
- **실행 단위**: 행 단위(`FOR EACH ROW`, 바뀐 행마다 한 번)와 문장 단위(SQL 문 하나당 한 번)가 있다. 행 트리거 안에서는 `NEW`(바뀐 뒤 값)·`OLD`(바뀌기 전 값)로 행을 참조한다. INSERT 는 `NEW` 만, DELETE 는 `OLD` 만, UPDATE 는 둘 다 의미가 있다. 지원 범위는 DBMS 마다 다르다(MySQL 은 행 단위만 지원하고 뷰 트리거가 없다).
- **쓰임**: 감사(audit) 로그, 파생 값 자동 갱신(재고 수량 등), 선언적 제약으로 표현하기 어려운 복잡한 무결성 규칙.
- **주의**: 트리거 안에서는 보통 `COMMIT`·`ROLLBACK` 같은 트랜잭션 제어문(TCL)을 쓸 수 없다. 트리거는 호출한 문장의 트랜잭션에 속하기 때문이다. 트리거가 다른 트리거를 연쇄로 부르면 동작을 추적하기 어렵고 성능도 나빠진다.

구성 요소를 묶어 기억하면 좋다: 선언부(`CREATE TRIGGER`) → 이벤트(`BEFORE/AFTER INSERT…ON 테이블`) → 시작·종료(`BEGIN … END`) → 제어·SQL·예외 처리.
