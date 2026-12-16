---
id: skct-math-q04
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.2
choices:
- 8%
- 10%
- 12%
- 13%
- 25%
answerIndex: 1
reviewTarget:
  cardId: skct-math-c02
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

한 상품의 원가는 24,000원이다. 정가를 원가보다 25% 높게 정한 뒤, 정가에서 12% 할인해 판매했다. 이때 원가 기준 이익률은 몇 %인가?

## 해설

정답: ②
정가는 24,000×1.25=30,000원이고, 할인 판매가는 30,000×0.88=26,400원이다. 이익은 26,400−24,000=2,400원이므로 원가 기준 이익률은 2,400÷24,000×100=10%이다.

- ① 오답. 이익률이 8%라면 판매가가 25,920원이어야 하지만 실제 판매가는 26,400원이다.
- ② 정답. 할인 후 판매가를 구해 원가 기준으로 이익률을 계산했다.
- ③ 오답. 할인율 12%를 이익률로 그대로 옮긴 값이다.
- ④ 오답. 25%와 12%를 단순히 빼서 구한 값이다.
- ⑤ 오답. 원가에 붙인 정가 인상률을 실제 이익률로 본 값이다.
