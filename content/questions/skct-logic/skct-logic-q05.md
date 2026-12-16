---
id: skct-logic-q05
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.2.1
choices:
- 은채
- 지호
- 나린
- 도윤
- 서윤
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
  - 지적 P0 0·P1 0·P2 2 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

은채, 지호, 나린, 도윤, 서윤이 발표 순서를 정한다. 다음 조건을 모두 만족할 때 반드시 첫 번째로 발표하는 사람은 누구인가?

- 은채는 지호보다 먼저 발표한다.
- 나린은 도윤 바로 앞에서 발표한다.
- 지호는 서윤보다 먼저 발표한다.
- 은채는 나린보다 먼저 발표한다.

## 해설

정답: ①
은채는 지호보다 먼저이고, 지호는 서윤보다 먼저이므로 은채·지호·서윤은 이 순서를 지킨다. 또 은채는 나린보다 먼저이고, 나린은 도윤 바로 앞이므로 은채는 나린과 도윤보다도 먼저다. 결국 은채는 다른 네 사람 모두보다 앞서야 하므로 반드시 첫 번째다. 나린-도윤은 붙어 있어야 하지만, 그 묶음이 지호·서윤의 앞, 사이, 뒤 중 어디에 오는지는 정해지지 않는다.
- ① 정답: 은채는 지호와 나린보다 앞서고, 그 뒤에 있는 도윤과 서윤보다도 앞선다.
- ② 오답: 지호보다 은채가 먼저여야 한다.
- ③ 오답: 나린보다 은채가 먼저여야 한다.
- ④ 오답: 도윤은 나린 바로 뒤이므로 첫 번째가 될 수 없다.
- ⑤ 오답: 서윤보다 지호가 먼저이고, 지호보다 은채가 먼저다.
