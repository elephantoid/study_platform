---
id: eip-db-q073
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.4.1
choices:
- 정규화를 하면 모든 조회가 항상 느려진다
- 먼저 정규화로 이상 현상을 없애고, 성능 요구를 충족하지 못하는 부분만 반정규화한다
- 반정규화를 먼저 하고 마지막에 정규화한다
- 반정규화는 입력·수정 성능을 높이는 것이 주목적이다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c043
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

정규화와 반정규화의 관계에 대한 설명으로 가장 적절한 것은?

## 해설

정답: ②

- ① 정규화로 행 폭이 줄면 스캔이 빨라질 수 있고, 분해한 테이블을 조인해야 하는 조회는 느려질 수 있다. 항상 느려지는 것은 아니다.
- ② 정답.
- ③ 순서가 반대다.
- ④ 반정규화는 주로 조회 성능을 위해 적용한다. 중복을 추가하는 방식은 갱신 시 동기화 비용을 늘릴 수 있다.
