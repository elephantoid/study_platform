---
id: eip-db-q061
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.1
choices:
- 해시 파티셔닝
- 범위 파티셔닝
- 목록 파티셔닝
- 수직 분할
answerIndex: 1
reviewTarget:
  cardId: eip-db-c034
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

주문일자를 파티션 키로, 매월 1일 이상 다음 달 1일 미만인 구간마다 파티션을 두고 오래된 달은 파티션째 지우려 한다. 알맞은 파티셔닝 방식은?

## 해설

정답: ②

- ① 값을 고르게 흩뜨리므로 월 단위로 묶을 수 없다.
- ② 정답. 날짜 구간으로 나누는 범위 파티셔닝이다.
- ③ 정해진 값 목록으로 나누므로 계속 늘어나는 날짜에 맞지 않는다.
- ④ 열을 나누는 기법이다.
