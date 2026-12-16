---
id: skct-logic-q06
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.2.1
choices:
- 다은
- 민호
- 서진
- 다은 또는 민호
- 조건으로는 결정할 수 없다
answerIndex: 0
reviewTarget:
  cardId: skct-logic-c02
status: draft
generation:
  by: codex
  model: gpt-6-luna + claude-opus-5-5
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 'Gemini 교차 검수 1회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 0·P1 0·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

다은, 민호, 서진 중 한 명이 열쇠를 가져갔다. 세 사람의 진술 가운데 정확히 두 개가 참일 때, 열쇠를 가져간 사람은 누구인가?

- 다은: “제가 열쇠를 가져갔어요.”
- 민호: “다은이 열쇠를 가져갔어요.”
- 서진: “민호가 열쇠를 가져갔어요.”

## 해설

정답: ①
열쇠를 가져간 사람을 하나씩 가정해 진술의 참 개수를 센다. 다은이 가져갔다면 다은의 자기 진술과 민호의 진술이 참이고 서진의 진술은 거짓이므로 참이 정확히 두 개다. 민호가 가져갔다면 서진의 말만 참이고, 서진이 가져갔다면 참인 진술이 하나도 없다. 따라서 조건을 만족하는 사람은 다은이다.
- ① 정답: 다은이 가져간 경우에만 참인 진술이 정확히 두 개다.
- ② 오답: 민호가 가져가면 서진의 말만 참이어서 참이 하나다.
- ③ 오답: 서진이 가져가면 세 진술이 모두 거짓이다.
- ④ 오답: 조건을 만족하는 경우는 다은 하나뿐이다.
- ⑤ 오답: 세 경우를 각각 대입하면 다은으로 결정된다.
