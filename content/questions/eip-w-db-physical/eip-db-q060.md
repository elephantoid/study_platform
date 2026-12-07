---
id: eip-db-q060
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.5
choices:
- 자신보다 높은 등급의 객체를 읽을 수 없고, 낮은 등급의 객체에 쓸 수 없다
- 자신보다 낮은 등급의 객체를 읽을 수 없고, 높은 등급의 객체에 쓸 수 없다
- 역할이 같으면 등급과 관계없이 읽고 쓸 수 있다
- 소유자가 허락하면 등급과 관계없이 읽을 수 있다
answerIndex: 0
reviewTarget:
  cardId: eip-db-c033
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

벨-라파둘라(BLP) 모델의 규칙으로 옳은 것은?

## 해설

정답: ①

- ① 정답. 기밀성 모델이라 No Read Up, No Write Down 이다.
- ② 무결성 모델인 비바(Biba)의 규칙이다.
- ③ RBAC 에 가까운 설명이다.
- ④ DAC 에 가까운 설명이다.
