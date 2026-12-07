---
id: eip-pl-q033
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.4
choices:
- 함수의 반환 타입, 이름, 매개변수 타입을 미리 선언한다
- 함수 정의가 호출보다 뒤에 있을 때 컴파일러가 인자를 검사할 수 있게 한다
- 프로토타입에는 반드시 함수 본체({ })를 함께 써야 한다
- 여러 소스 파일이 공유하도록 헤더 파일에 모아 둔다
answerIndex: 2
reviewTarget:
  cardId: eip-pl-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

C 언어의 함수 프로토타입에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ③

- ① 옳다.
- ② 옳다.
- ③ 틀리다. `int add(int, int);` 처럼 본체 없이 선언할 수 있다.
- ④ 옳다.
