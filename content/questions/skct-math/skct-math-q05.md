---
id: skct-math-q05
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
- '20'
- '35'
- '44'
- '50'
- '56'
answerIndex: 3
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
  - 'Gemini 교차 검수 1회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 0·P1 0·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

직원 8명 중 3명을 뽑아 소위원회를 구성한다. 이 중 민수와 지현은 함께 선출될 수 없을 때, 가능한 소위원회 구성 방법은 몇 가지인가?

## 해설

정답: ④

조건이 없으면 $\binom{8}{3}=56$ 가지다. 민수와 지현이 함께 뽑히는 경우는 나머지 1명을 6명 중에서 고르는 6가지이므로 $56-6=50$ 가지다. (직접 세기: 둘 다 빠짐 $\binom{6}{3}=20$ + 둘 중 한 명만 $2×\binom{6}{2}=30$ = 50)

- ① 오답. 20 은 민수·지현이 모두 빠지는 경우만 센 값이다.
- ② 오답. 35 는 둘 다 빠지는 20가지에 민수만 뽑히는 15가지만 더하고 지현만 뽑히는 15가지를 빠뜨린 값이다.
- ③ 오답. 44 는 금지 경우를 순서를 따져 12가지로 세어 뺀 값이다. 위원회는 순서가 없다.
- ④ 정답. 여사건(둘 다 뽑힘 6가지)을 뺐다.
- ⑤ 오답. 56 은 조건을 적용하지 않은 전체 경우다.
