---
id: eip-db-q013
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.4
choices:
- WHERE
- HAVING
- ORDER BY
- 'ON'
answerIndex: 1
reviewTarget:
  cardId: eip-db-c008
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

부서별 평균 급여가 300 이상인 부서만 조회하려 할 때 빈칸에 들어갈 키워드는?

`SELECT 부서, AVG(급여) FROM 직원 GROUP BY 부서 ____ AVG(급여) >= 300;`

## 해설

정답: ②

- ① WHERE 는 그룹을 만들기 전 행 단위 조건이라 집계 함수를 쓸 수 없다.
- ② 정답. 그룹 단위 조건은 HAVING 이다.
- ③ 정렬 절이다.
- ④ ON 은 조인 조건을 지정하는 절이고 GROUP BY 뒤에 쓰지 않는다.
