---
id: eip-pl-q063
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
- 데이터를 삽입할 때마다 기존 데이터가 자동으로 정렬된다.
- 먼저 삽입된 데이터가 먼저 삭제되는 FIFO 구조이다.
- 삽입과 삭제가 모두 한쪽 끝에서만 이루어진다.
- 나중에 삽입된 데이터가 먼저 삭제되는 LIFO 구조이다.
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c007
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

큐(Queue)의 동작 특성으로 옳은 것은?

## 해설

정답: ②

- ① 큐는 삽입 순서에 따라 데이터를 처리하며 자동 정렬 기능은 없다.
- ② 정답. 큐는 삽입한 순서대로 삭제하는 선입선출 구조이다.
- ③ 일반적인 큐는 한쪽에서 삽입하고 반대쪽에서 삭제한다.
- ④ 후입선출(LIFO)은 스택의 특성이다.
