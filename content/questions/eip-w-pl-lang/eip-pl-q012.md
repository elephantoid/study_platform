---
id: eip-pl-q012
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
- A B C D
- D C B A
- B A D C
- D A B C
answerIndex: 3
reviewTarget:
  cardId: eip-pl-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

빈 스택에 A, B, C, D 를 차례로 push 할 수 있고 중간에 언제든 pop 할 수 있을 때, 출력 순서로 나올 수 없는 것은?

## 해설

정답: ④

- ① 하나 넣고 바로 꺼내기를 반복하면 된다.
- ② 모두 넣은 뒤 차례로 꺼내면 된다.
- ③ A·B 를 넣고 B·A 를 꺼낸 뒤, C·D 를 넣고 D·C 를 꺼내면 된다.
- ④ 정답. D 를 먼저 꺼내려면 A·B·C 가 모두 스택에 있어야 하므로 다음은 C 여야 한다. A 가 먼저 나올 수 없다.
