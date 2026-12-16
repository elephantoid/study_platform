---
id: skct-logic-q03
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.1.1
choices:
- 모든 C는 B이다.
- 모든 A는 B이다.
- 어떤 B는 C이다.
- 어떤 C는 B가 아니다.
- 모든 B는 A이다.
answerIndex: 3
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
  - 지적 P0 0·P1 0·P2 2 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

다음 전제가 모두 참일 때 반드시 거짓인 것은 무엇인가?

- 모든 C는 A이다.
- 모든 A는 B이다.
- 적어도 하나의 C가 존재한다.

## 해설

정답: ④
전제에 따라 C는 A에 포함되고, A는 다시 B에 포함된다. 따라서 C의 원소는 모두 B에 속한다. 따라서 C이면서 B가 아닌 원소는 있을 수 없으므로 ‘어떤 C는 B가 아니다’는 반드시 거짓이다. 세 번째 전제(C가 존재)는 ‘어떤 B는 C이다’를 반드시 참으로 만든다. ‘모든 B는 A’처럼 포함 방향을 반대로 놓은 문장은 전제만으로 참·거짓을 확정할 수 없다.
- ① 오답: C가 A에, A가 B에 포함되므로 반드시 참이다.
- ② 오답: 전제 그대로이므로 반드시 참이다.
- ③ 오답: 존재하는 C는 B에도 속하므로 반드시 참이다.
- ④ 정답: 존재하는 모든 C는 B에 속하므로 C이면서 B가 아닌 원소는 없다.
- ⑤ 오답: B가 A보다 넓을 수도 있지만, 두 집합이 같을 수도 있어 반드시 거짓은 아니다.
