---
id: eip-db-q091
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.4
choices:
- RIGHT OUTER JOIN
- INNER JOIN
- LEFT OUTER JOIN
- CROSS JOIN
answerIndex: 2
reviewTarget:
  cardId: eip-db-c018
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

두 테이블을 조인할 때 왼쪽 테이블의 모든 행을 결과에 남기고, 오른쪽 테이블에 대응 행이 없으면 오른쪽 열을 NULL로 표시하는 조인은?

## 해설

정답: ③

- ① RIGHT OUTER JOIN은 오른쪽 테이블의 행을 모두 보존한다.
- ② INNER JOIN은 양쪽에 조인 조건을 만족하는 행만 결과에 남긴다.
- ③ 정답. LEFT OUTER JOIN은 왼쪽 행을 모두 보존하고 대응하는 오른쪽 행이 없으면 오른쪽 열에 NULL을 채운다.
- ④ CROSS JOIN은 두 테이블의 행을 조건 없이 조합한다.
