---
id: eip-db-c047
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.5.4
reviewTarget:
  cardId: eip-db-c029
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

SQL 성능 튜닝은 무엇을 보고 어떻게 개선하는가?

## 해설

**SQL 튜닝**은 같은 결과를 더 적은 자원(I/O·CPU·메모리)으로 얻도록 SQL 과 접근 경로를 바꾸는 일이다.

- **실행 계획 확인**: `EXPLAIN`(오라클 `EXPLAIN PLAN`)으로 옵티마이저가 고른 접근 방법(전체 스캔·인덱스 스캔), 조인 방식(Nested Loop·Hash·Sort Merge), 조인 순서를 본다.
- **옵티마이저**: 규칙 기반(RBO, 우선순위 규칙)과 비용 기반(CBO, 통계로 비용 추정)이 있다. 지금은 CBO 가 기본이라 **통계 정보를 최신으로** 유지하는 것이 중요하다. 필요하면 **힌트**로 경로를 지정한다.
- **개선 방법**
  - 인덱스를 추가하거나 조정하고, 인덱스를 못 쓰게 만드는 조건(열 가공, 형 변환, 앞 `%` LIKE)을 고친다.
  - 필요한 열만 SELECT 한다(`SELECT *` 지양). 조인 순서와 방식을 바꾼다.
  - 결과가 같은지 확인한 뒤 서브쿼리를 조인이나 `EXISTS` 로 바꾼다(조인은 짝이 여럿이면 행이 늘어난다). 부분 범위 처리를 한다.
  - 반복 실행 SQL 은 바인드 변수를 써서 하드 파싱을 줄인다.
- 튜닝 순서: 문제 SQL 찾기(느린 쿼리 로그·AWR) → 실행 계획 분석 → 개선 → 결과와 부작용 검증.
