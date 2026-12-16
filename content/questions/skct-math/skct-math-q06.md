---
id: skct-math-q06
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.2.1
choices:
- 19/66
- 25/72
- 19/132
- 47/66
- 1/3
answerIndex: 0
reviewTarget:
  cardId: skct-math-c03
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
  - 'Gemini 교차 검수 2회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 0·P1 1·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

주머니에 빨간 구슬 5개, 파란 구슬 4개, 초록 구슬 3개가 들어 있다. 구슬 2개를 한 번에 꺼낼 때, 두 구슬의 색이 같을 확률은 얼마인가?

## 해설

정답: ①

12개 중 2개를 동시에 꺼내는 경우는 $\binom{12}{2}=66$ 가지다. 같은 색은 빨강 $\binom{5}{2}=10$, 파랑 $\binom{4}{2}=6$, 초록 $\binom{3}{2}=3$ 으로 19가지, 확률은 $\frac{19}{66}$ 이다.

- ① 정답. 같은 색 19가지 ÷ 전체 66가지.
- ② 오답. $\frac{25}{72}=\frac{25+16+9}{144}$ 는 꺼낸 구슬을 되돌려 넣는(복원) 경우의 확률이다.
- ③ 오답. $\frac{19}{132}$ 는 분모만 순서를 따진 $12×11=132$ 로 바꾸고 분자는 그대로 둔 값이다. 순서를 따지면 분자도 38이 되어 결과는 같다.
- ④ 오답. $\frac{47}{66}$ 은 두 색이 서로 다를 확률(여사건)이다.
- ⑤ 오답. 색이 3가지라고 $\frac{1}{3}$ 로 본 값이다. 확률은 색의 가짓수가 아니라 색별 구슬 수와 비복원 추출로 정해진다(색마다 4개씩이어도 $\frac{18}{66}=\frac{3}{11}$).
