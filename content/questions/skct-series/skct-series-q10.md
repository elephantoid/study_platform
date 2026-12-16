---
id: skct-series-q10
topicId: skct-series
sourceId: skct-original
type: mcq
difficulty: advanced
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.3
choices:
- '9'
- '18'
- '19'
- '20'
- '21'
answerIndex: 2
reviewTarget:
  cardId: skct-series-c03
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
  - 'Gemini 교차 검수 1회(2026-12-17, 생성 계열 OpenAI 와 다름): pass'
  - 지적 P2 1건 — 표현·난이도 지적을 반영함(반영 뒤 재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음 수열에서 물음표에 들어갈 수를 구하라.

$2, 3, 5, 4, 2, 7, 3, 5, 14, 5, 4, ?$

## 해설

정답: ③

세 항씩 묶으면 $(2,3,5)$, $(4,2,7)$, $(3,5,14)$, $(5,4,?)$ 다. 묶음마다 셋째 항은 앞 두 항의 곱에서 1을 뺀 값이다: $2×3-1=5$, $4×2-1=7$, $3×5-1=14$. 따라서 $5×4-1=19$ 다. 첫째·둘째 항끼리는 규칙이 없으므로 묶음 안의 관계로 찾아야 한다.

- ① 9 는 곱 대신 합 $5+4$ 로 계산한 값이다.
- ② 18 은 $5×4$ 에서 2를 뺀 값이다.
- ③ 정답. $5×4-1=19$.
- ④ 20 은 곱만 하고 1을 빼지 않은 값이다.
- ⑤ 21 은 1을 빼는 대신 더한 값이다.
