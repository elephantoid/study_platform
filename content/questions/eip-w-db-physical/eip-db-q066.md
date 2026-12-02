---
id: eip-db-q066
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.5
choices:
- 공간 지역성
- 시간 지역성
- 순차 지역성
- 참조 무결성
answerIndex: 1
reviewTarget:
  cardId: eip-db-c038
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

한 번 참조된 데이터가 가까운 시간 안에 다시 참조될 가능성이 높다는 성질은?

## 해설

정답: ②

- ① 참조한 위치의 근처가 곧 참조될 가능성이 높다는 성질이다.
- ② 정답. 시간 지역성이다(반복문, 자주 쓰는 변수).
- ③ 데이터를 차례대로 접근하는 성질이다.
- ④ 지역성이 아니라 외래키에 관한 무결성 규칙이다.
