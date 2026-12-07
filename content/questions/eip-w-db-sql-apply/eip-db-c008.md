---
id: eip-db-c008
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.4
reviewTarget:
  cardId: eip-db-c009
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

그룹 함수(집계 함수)와 GROUP BY·HAVING, ROLLUP·CUBE 는 어떻게 동작하는가?

## 해설

**그룹 함수**는 여러 행을 하나의 값으로 요약한다: `COUNT`, `SUM`, `AVG`, `MAX`, `MIN`, `STDDEV`, `VARIANCE`.

- `GROUP BY 열`: 같은 값끼리 묶어 그룹마다 한 행을 낸다. SELECT 목록에는 GROUP BY 열(과 그 열로 만든 식), 집계식, 상수만 올 수 있다.
- `HAVING 조건`: **그룹에 대한 조건**이다. 집계 결과로 거를 때 쓴다(`HAVING COUNT(*) >= 2`). 행에 대한 조건은 `WHERE` 가 그룹을 만들기 전에 적용한다.
- 논리적 실행 순서: `FROM → WHERE → GROUP BY → HAVING → SELECT → ORDER BY`.
- **NULL 처리**: `COUNT(*)` 는 모든 행을 세고, `COUNT(열)`·`SUM`·`AVG` 는 NULL 을 **빼고** 계산한다.
- **ROLLUP(A, B)**: (A,B) 소계 + A 소계 + 총계. 계층적 소계다.
- **CUBE(A, B)**: 모든 조합의 소계, 즉 (A,B), A, B, 총계.
- **GROUPING SETS**: 원하는 묶음만 지정한다.
