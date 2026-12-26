---
id: eip-db-q092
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
- 급여 > (SELECT MIN(급여) FROM 직원 WHERE 부서 = 10)
- 급여 > (SELECT MAX(급여) FROM 직원 WHERE 부서 = 10)
- 급여 < (SELECT MIN(급여) FROM 직원 WHERE 부서 = 10)
- 급여 = (SELECT MAX(급여) FROM 직원 WHERE 부서 = 10)
answerIndex: 0
reviewTarget:
  cardId: eip-db-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-17'
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  reasons:
  - CC 가 다시 쓴 카드의 다른 계열 검수 (codex exec 직접 호출, effort medium)
  at: '2026-12-17'
---

## 문제

10번 부서에 직원이 한 명 이상 있고 그 급여에 NULL 이 없다. `WHERE 급여 > ANY (SELECT 급여 FROM 직원 WHERE 부서 = 10)` 과 항상 같은 행을 고르는 조건은?

## 해설

정답: ①

- ① 정답. `> ANY` 는 서브쿼리 결과 중 하나라도 작으면 참이므로, 가장 작은 값보다 크기만 하면 된다.
- ② `> ALL` 과 같은 뜻이다. 모든 값보다 커야 하므로 최댓값보다 커야 한다.
- ③ 최솟값보다 작은 행은 `> ANY` 를 만족하지 않는다. `< ALL` 에 해당한다.
- ④ 최댓값과 같은 행만 고르므로, 최솟값보다 크지만 최댓값과 다른 행을 놓친다.
