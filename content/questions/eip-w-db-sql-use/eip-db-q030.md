---
id: eip-db-q030
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.3
choices:
- '4'
- '5'
- '6'
- '3'
answerIndex: 2
reviewTarget:
  cardId: eip-db-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

테이블 A 에 x 값이 1, 2, 3, 3 인 4개 행이, 테이블 B 에 x 값이 3, 4 인 2개 행이 있다. `SELECT x FROM A UNION ALL SELECT x FROM B` 의 결과 행 수는?

## 해설

정답: ③

- ① UNION(중복 제거)의 결과 1, 2, 3, 4 의 행 수다.
- ② 중복을 일부만 지운 값이다.
- ③ 정답. UNION ALL 은 중복을 지우지 않으므로 4 + 2 = 6 행이다.
- ④ 어느 연산자의 결과도 아니다.
