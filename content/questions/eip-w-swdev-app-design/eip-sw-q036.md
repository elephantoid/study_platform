---
id: eip-sw-q036
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.2.2
choices:
- 데코레이터(Decorator)
- 옵서버(Observer)
- 퍼사드(Facade)
- 메멘토(Memento)
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

한 객체의 상태가 바뀌면 그 객체에 등록된 다른 객체들에게 자동으로 알리는 패턴은?

## 해설

정답: ②

- ① 객체에 기능을 동적으로 덧붙이는 구조 패턴이다.
- ② 정답. 발행-구독 관계를 만든다.
- ③ 서브시스템에 단순한 창구를 주는 구조 패턴이다.
- ④ 객체의 상태를 저장했다가 복원하는 행위 패턴이다.
