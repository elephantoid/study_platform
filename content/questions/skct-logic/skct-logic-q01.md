---
id: skct-logic-q01
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.1.1
choices:
- 모든 R은 T이다.
- 어떤 T는 S이다.
- 어떤 R도 T가 아니다.
- 모든 T는 R이다.
- 어떤 R은 T이다.
answerIndex: 2
reviewTarget:
  cardId: skct-logic-c01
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

전제가 모두 참일 때 반드시 참인 결론은 무엇인가?

- 모든 R은 S이다.
- 어떤 S도 T가 아니다.

## 해설

정답: ③

‘모든 R은 S’이므로 R은 S 안에 있고, ‘어떤 S도 T가 아니다’이므로 S와 T는 겹치지 않는다. S 안에 있는 R도 T와 겹칠 수 없으므로 ‘어떤 R도 T가 아니다’가 반드시 참이다.

- ① 오답. R은 T와 겹치지 않으므로 R이 하나라도 있으면 거짓이다.
- ② 오답. S와 T는 겹치지 않으므로 T이면서 S인 것은 없다. 반드시 거짓이다.
- ③ 정답. R ⊂ S 이고 S ∩ T = ∅ 이므로 R ∩ T = ∅ 이다.
- ④ 오답. T가 R에 포함된다는 정보는 전제에 없다. T가 있다면 T는 S 밖에 있으므로 오히려 R도 아니다.
- ⑤ 오답. R과 T는 겹치지 않으므로 ‘어떤 R은 T이다’는 성립하지 않는다.
