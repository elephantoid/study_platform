---
id: skct-logic-q02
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
- 모든 M은 L이다.
- 어떤 K는 M이 아니다.
- 어떤 L은 M이다.
- 어떤 K는 L이다.
- 어떤 L도 M이 아니다.
answerIndex: 4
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

다음 전제가 참일 때 결론 ‘어떤 K도 M이 아니다’를 반드시 이끌어내려면 빈칸에 들어갈 전제로 가장 알맞은 것은?

- 모든 K는 L이다.
- ______

## 해설

정답: ⑤
첫 전제는 K가 L의 부분집합이라는 뜻이다. 결론에서 K와 M이 겹치지 않음을 보이려면, 더 넓은 집합인 L과 M부터 겹치지 않는다는 전제가 있으면 충분하다. ‘어떤 L도 M이 아니다’가 참이면 L에 속한 K도 M에 속할 수 없으므로 결론이 따라온다. 나머지 선택지는 일부 원소에 관한 말이거나, L과 M의 포함 관계만 말하므로 K와 M의 겹침을 막지 못한다.
- ① 오답: M이 L에 포함되어도 K와 M이 겹칠 수 있다.
- ② 오답: 일부 K가 M이 아니라는 사실만으로 모든 K와 M의 겹침을 배제할 수 없다.
- ③ 오답: L과 M이 겹친다는 정보는 K와 M이 겹치지 않는다는 결론을 보장하지 않는다.
- ④ 오답: K가 L에 속하는 원소를 가진다는 정보일 뿐, K와 M의 관계는 제한하지 않는다.
- ⑤ 정답: L과 M이 서로 겹치지 않으므로 L에 포함된 K도 M과 겹치지 않는다.
