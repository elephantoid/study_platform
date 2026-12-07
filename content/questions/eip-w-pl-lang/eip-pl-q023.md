---
id: eip-pl-q023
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
- public > protected > 패키지 접근(제어자 생략) > private
- public > 패키지 접근(제어자 생략) > protected > private
- protected > public > 패키지 접근(제어자 생략) > private
- public > private > protected > 패키지 접근(제어자 생략)
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

Java 접근 제어자를 접근 범위가 넓은 것부터 바르게 나열한 것은?

## 해설

정답: ①

- ① 정답. protected 는 같은 패키지와 다른 패키지의 하위 클래스(구현 안)에서, 패키지 접근은 같은 패키지에서만 접근한다.
- ② protected 가 패키지 접근보다 넓다.
- ③ public 이 가장 넓다.
- ④ private 이 가장 좁다.
