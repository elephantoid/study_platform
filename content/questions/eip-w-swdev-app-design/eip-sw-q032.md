---
id: eip-sw-q032
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.2.1
choices:
- SRP
- OCP
- LSP
- ISP
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

새로운 기능을 추가할 때 기존 코드를 수정하지 않고 확장할 수 있어야 한다는 객체지향 설계 원칙은?

## 해설

정답: ②

- ① 클래스는 하나의 책임만 가져야 한다는 원칙이다.
- ② 정답. 확장에는 열려 있고 변경에는 닫혀 있어야 한다.
- ③ 하위 클래스가 상위 클래스를 대체할 수 있어야 한다는 원칙이다.
- ④ 사용하지 않는 메서드에 의존하지 않도록 인터페이스를 나누라는 원칙이다.
