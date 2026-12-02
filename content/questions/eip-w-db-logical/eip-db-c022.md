---
id: eip-db-c022
topicId: eip-w-db-logical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.1.3
reviewTarget:
  cardId: eip-db-c023
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

시스템 카탈로그와 뷰는 DBMS 안에서 어떤 관계이며, 카탈로그는 어떻게 관리되는가?

## 해설

**시스템 카탈로그**는 DBMS 가 스스로 관리하는 메타데이터 저장소다(데이터 사전과 같은 개념). 테이블·열·인덱스·뷰·사용자·권한·통계 정보가 들어 있다. 카탈로그 자체도 **릴레이션(테이블)** 형태로 저장되므로 SQL 로 조회할 수 있다.

- DDL 로 뷰를 만들면 **뷰의 정의(SELECT 문)** 가 카탈로그에 기록된다. 뷰를 조회하면 DBMS 가 카탈로그에서 정의를 읽어 기본 테이블에 대한 질의로 바꿔 실행한다(뷰 확장).
- 카탈로그 정보는 보통 **뷰 형태로 사용자에게 공개**된다. 예: `INFORMATION_SCHEMA.VIEWS`, 오라클의 `USER_VIEWS`·`ALL_TABLES`.
- 갱신은 DDL 실행에 따라 DBMS 가 한다. 사용자는 권한이 허용하는 범위에서 조회한다.
- 질의 최적화기는 카탈로그의 통계(행 수, 값 분포, 인덱스 유무)를 보고 실행 계획을 고른다.
