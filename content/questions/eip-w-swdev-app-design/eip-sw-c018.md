---
id: eip-sw-c018
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.2.1
reviewTarget:
  cardId: eip-sw-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

객체지향 설계 원칙 SOLID 는 무엇인가?

## 해설

| 원칙 | 뜻 |
|---|---|
| **SRP** 단일 책임 원칙 | 클래스는 **하나의 책임**만 갖는다(변경 이유가 하나) |
| **OCP** 개방-폐쇄 원칙 | **확장에는 열려** 있고 **변경에는 닫혀** 있어야 한다(기존 코드를 고치지 않고 기능 추가) |
| **LSP** 리스코프 치환 원칙 | 하위 클래스는 상위 클래스를 **대체**해도 프로그램이 올바르게 동작해야 한다 |
| **ISP** 인터페이스 분리 원칙 | 클라이언트는 자신이 쓰지 않는 메서드에 의존하지 않아야 한다(큰 인터페이스를 작게 나눈다) |
| **DIP** 의존 역전 원칙 | 상위 모듈과 하위 모듈 모두 구체 구현이 아니라 **추상화(인터페이스)에 의존**한다. 세부 구현이 추상화에 맞춘다 |

객체지향의 기본 특성(캡슐화, 상속, 다형성, 추상화, 정보 은닉)과 함께 묶어 본다. SOLID 를 지키면 결합도가 낮아지고 변경에 강해진다.
