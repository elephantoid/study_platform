---
id: eip-db-c014
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.5
reviewTarget:
  cardId: eip-db-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 사전(data dictionary)은 무엇이며, 누가 쓰고 누가 갱신하는가?

## 해설

**데이터 사전**은 DB 에 대한 데이터, 즉 **메타데이터**를 저장한 곳이다. 테이블·열·타입·제약·인덱스·뷰·사용자·권한 정보가 들어 있다. **시스템 카탈로그**라고도 한다.

- **갱신 주체**: DBMS 가 스스로 갱신한다. DDL 을 실행하면 사전이 바뀐다. 사용자는 사전에 직접 DML 을 실행해 구조를 바꾸지 않는다(교재 기준. 일부 DBMS 는 높은 권한에 한해 허용하지만 권장하지 않는다).
- **조회**: 사용자도 SELECT 로 조회할 수 있다. 예: 오라클 `USER_TABLES`·`ALL_TAB_COLUMNS`, 표준 `INFORMATION_SCHEMA.TABLES`, MySQL `SHOW TABLES`.
- **이용자**: DBMS 의 질의 최적화기·권한 검사기, DBA, 응용 개발자.
- **데이터 디렉터리**: 사전 정보에 접근하는 데 필요한 위치 정보를 관리하는 곳이다. 시스템만 접근한다.
