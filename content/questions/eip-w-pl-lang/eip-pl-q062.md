---
id: eip-pl-q062
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.2.2
choices:
- 객체의 속성을 외부에서 직접 변경할 수 있도록 모두 공개하는 원칙이다.
- 같은 인터페이스나 상위 타입을 통해 서로 다른 객체의 동작을 호출할 수 있다.
- 클래스가 다른 클래스의 구현 내용을 반드시 복사해 새 클래스를 만드는 원칙이다.
- 프로그램 실행 중 객체의 메서드 호출은 항상 변수의 선언 타입만으로 결정된다.
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c011
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

객체지향 프로그래밍의 다형성에 대한 설명으로 옳은 것은?

## 해설

정답: ②

- ① 속성과 구현을 감추고 접근을 통제하는 캡슐화에 어긋난다.
- ② 정답. 다형성은 같은 호출 형태가 실제 객체의 종류에 따라 서로 다른 동작으로 이어질 수 있게 한다.
- ③ 상속은 구현을 복사하는 것이 아니라 클래스 간 계층 관계를 정의한다.
- ④ 오버라이딩된 인스턴스 메서드는 실행 시 실제 객체의 메서드가 선택될 수 있다.
