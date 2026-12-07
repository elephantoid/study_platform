---
id: eip-ism-q027
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.1
choices:
- '10'
- '20'
- '45'
- '90'
answerIndex: 2
reviewTarget:
  cardId: eip-ism-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

10명이 서로 1:1 로 비밀 통신을 한다. 사용자 쌍마다 다른 대칭키 하나를 양방향으로 공유할 때 필요한 키의 개수는?

## 해설

정답: ③

- ① 사람 수만큼으로는 쌍마다 다른 키를 둘 수 없다.
- ② 공개키 방식에서 필요한 키 수(2n)다.
- ③ 정답. n(n−1)/2 = 10 × 9 / 2 = 45 개다.
- ④ 순서를 구분해 두 번 센 값이다.
