---
id: eip-db-c007
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.3
reviewTarget:
  cardId: eip-db-c008
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

윈도우 함수는 무엇이며, GROUP BY 집계와 무엇이 다른가?

## 해설

**윈도우 함수**는 행을 줄이지 않고 각 행 옆에 "그 행이 속한 범위(윈도우)의 계산 결과"를 붙인다. 반면 GROUP BY 는 그룹마다 한 행으로 **줄인다**.

```sql
SELECT 이름, 부서, 급여,
       RANK() OVER (PARTITION BY 부서 ORDER BY 급여 DESC) AS 부서내순위,
       SUM(급여) OVER (PARTITION BY 부서)                 AS 부서합계
FROM 직원;
```

- `OVER ( PARTITION BY … ORDER BY … [ROWS/RANGE …] )`: 묶을 범위, 순서, 프레임을 정한다.
- **순위 함수**: `RANK`(동순위 다음 번호를 건너뜀: 1,1,3), `DENSE_RANK`(건너뛰지 않음: 1,1,2), `ROW_NUMBER`(동점이어도 1,2,3).
- **집계 함수**를 윈도우로 쓸 수 있다: `SUM/AVG/COUNT … OVER(…)`. OVER 에 ORDER BY 를 주고 프레임을 생략하면 기본 프레임이 `RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW` 가 되어 누적 집계(SUM 이면 누적 합)가 된다. RANGE 라서 현재 행과 정렬값이 같은 동점 행까지 함께 포함한다.
- **행 순서 함수**: `LAG`(앞 행 값), `LEAD`(뒤 행 값), `FIRST_VALUE`, `LAST_VALUE`.
- **비율 함수**: `PERCENT_RANK`, `CUME_DIST`, `NTILE(n)`.
