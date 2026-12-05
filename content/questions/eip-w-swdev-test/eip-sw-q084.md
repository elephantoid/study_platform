---
id: eip-sw-q084
topicId: eip-w-swdev-test
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.1.1
choices:
- -1, 0, 100, 101
- 10, 50, 90
- 0, 50, 100
- -100, 200
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c049
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

정수 점수의 유효 범위가 0 이상 100 이하일 때, 양쪽 경계값과 각각에 바로 인접한 범위 밖 값을 고른 것은?

## 해설

정답: ①

- ① 정답. 경계(0, 100)와 그 바로 바깥(-1, 101)을 검사한다.
- ② 구간 안의 대표값으로, 동등 분할에 가깝다.
- ③ 경계 바깥 값을 빼먹었다.
- ④ 경계와 멀리 떨어진 값이다.
