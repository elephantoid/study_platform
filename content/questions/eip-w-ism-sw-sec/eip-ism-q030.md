---
id: eip-ism-q030
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.3
choices:
- 외부에서 배열 내용을 바꿀 수 있다 — 배열의 복사본을 반환한다
- 배열이 자동으로 암호화된다 — 대책이 필요 없다
- 메모리가 해제된다 — 반환 후 다시 할당한다
- SQL 삽입이 발생한다 — 바인드 변수를 쓴다
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

클래스가 private 배열 필드의 참조를 public 메서드로 그대로 반환할 때 생기는 문제와 대책은?

## 해설

정답: ①

- ① 정답. 참조를 넘기면 외부 코드가 내부 상태를 바꿀 수 있다(캡슐화 약점).
- ② 참조 반환이 암호화를 일으키지 않는다.
- ③ 참조를 반환해도 메모리가 해제되지 않는다.
- ④ SQL 과 관계없다.
