---
id: eip-pl-q013
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.2
choices:
- A B C * + D -
- A B + C * D -
- A B C D * + -
- + A - * B C D
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

중위 표기식 `A + B * C - D` 를 후위 표기식으로 바르게 바꾼 것은?

## 해설

정답: ①

- ① 정답. 곱셈을 먼저 묶어 A + (B C *), 왼쪽부터 덧셈 뒤 D 를 뺀다.
- ② (A + B) * C - D 의 후위 표기다.
- ③ A - (B + C * D) 의 후위 표기다.
- ④ A + (B * C - D) 의 전위 표기다.
