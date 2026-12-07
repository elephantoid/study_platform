---
id: eip-db-q035
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.5
choices:
- 10번 부서의 최저 급여보다 급여가 많은 행
- 10번 부서의 최고 급여보다 급여가 많은 행
- 10번 부서 급여 중 하나와 같은 행
- 10번 부서에 직원이 있으면 모든 행
answerIndex: 1
reviewTarget:
  cardId: eip-db-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

10번 부서에 직원이 한 명 이상 있고 그 급여에 NULL 이 없다. `WHERE 급여 > ALL (SELECT 급여 FROM 직원 WHERE 부서 = 10)` 이 고르는 행은?

## 해설

정답: ②

- ① 이것은 `> ANY` 의 의미다.
- ② 정답. 모든 값보다 커야 하므로 최댓값보다 커야 한다.
- ③ 이것은 `IN` 또는 `= ANY` 의 의미다.
- ④ 이것은 `EXISTS` 의 의미다.
