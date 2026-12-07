---
id: eip-db-q020
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.2
choices:
- 한 릴레이션 안에 똑같은 튜플이 두 번 나타날 수 없다
- 튜플 사이에는 순서가 없다
- 속성값은 더 나눌 수 없는 원자값이다
- 속성의 순서가 바뀌면 다른 릴레이션이 된다
answerIndex: 3
reviewTarget:
  cardId: eip-db-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

릴레이션의 특성으로 옳지 않은 것은?

## 해설

정답: ④

- ① 옳다. 릴레이션은 튜플의 집합이라 중복이 없다.
- ② 옳다. 집합이므로 순서가 없다.
- ③ 옳다. 제1정규형의 조건이기도 하다.
- ④ 틀리다. 속성은 이름으로 구분하므로 열 순서가 바뀌어도 같은 릴레이션이다.
