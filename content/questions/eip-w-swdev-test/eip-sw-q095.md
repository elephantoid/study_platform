---
id: eip-sw-q095
topicId: eip-w-swdev-test
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.2.3
choices:
- 하향식 통합 — 테스트 스텁
- 상향식 통합 — 테스트 스텁
- 빅뱅 통합 — 테스트 드라이버와 스텁 모두
- 하향식 통합 — 테스트 드라이버만
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c055
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

통합 테스트 방식과 필요한 시험용 모듈이 바르게 짝지어진 것은?

## 해설

정답: ①

- ① 정답. 아직 없는 하위 모듈을 스텁으로 대신한다.
- ② 상향식은 상위 모듈 역할의 드라이버가 필요하다.
- ③ 빅뱅은 한꺼번에 통합해 시험용 모듈이 필요 없다.
- ④ 하향식은 스텁이 필요하다.
