---
id: eip-db-c019
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.5
reviewTarget:
  cardId: eip-db-c010
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서브쿼리의 종류와 IN·EXISTS·ANY·ALL 은 어떻게 동작하는가?

## 해설

**서브쿼리**는 SQL 문 안에 들어간 SELECT 다. 괄호로 감싼다.

- **위치별 이름**: WHERE·HAVING 안은 중첩 서브쿼리, FROM 안은 **인라인 뷰**, SELECT 목록 등에서 값 하나로 쓰이면 **스칼라 서브쿼리**(한 열, 많아야 한 행. 0행이면 NULL 이 된다).
- **결과 행 수별**: 단일 행 서브쿼리에는 `=, <, >` 를 쓴다. 다중 행 서브쿼리에는 `IN, ANY(SOME), ALL, EXISTS` 를 쓴다. 단일 행 연산자에 여러 행이 오면 오류다.
- **연관(상관) 서브쿼리**: 바깥 쿼리의 열을 참조해 바깥 행마다 다시 평가된다.
- `IN (목록)`: 목록에 있는 값과 하나라도 같으면 참이다.
- 서브쿼리 결과가 비어 있지 않고 NULL 이 없으면, `> ANY` 는 결과의 **최솟값**보다 클 때, `> ALL` 은 **최댓값**보다 클 때 참이다. 결과가 비어 있으면 ANY 는 거짓, ALL 은 참이다. NULL 이 섞이면 결과가 UNKNOWN 이 될 수 있다.
- `EXISTS (서브쿼리)`: 서브쿼리가 한 행이라도 돌려주면 참이다(값이 아니라 존재 여부만 본다).
- **함정**: `NOT IN` 의 목록에 NULL 이 하나라도 있으면 결과가 참이 될 수 없어(거짓 또는 UNKNOWN) 아무 행도 고르지 않는다.
