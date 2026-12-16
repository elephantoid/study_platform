---
id: skct-data-q06
topicId: skct-data
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.2.1.2
choices:
- 생산량이 가장 많은 A의 불량률은 2%다.
- B의 불량률은 C의 불량률보다 낮다.
- C와 E의 불량품 수는 같다.
- D의 불량률은 A보다 3%p 높다.
- 전체 불량률은 2.5%다.
answerIndex: 0
reviewTarget:
  cardId: skct-data-c02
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

다음은 품목별 생산량과 불량품 수를 나타낸 가상 자료다. 불량률(%)은 (불량품 수 ÷ 생산량) × 100 이다. 자료에 대한 설명으로 옳은 것은?

| 품목 | 생산량(개) | 불량품 수(개) |
|---|---:|---:|
| A | 500 | 10 |
| B | 420 | 14 |
| C | 360 | 9 |
| D | 300 | 12 |
| E | 240 | 6 |

## 해설

정답: ①
A의 불량률은 $10 ÷ 500 × 100 = 2\%$다. 생산량도 표에서 가장 많으므로 설명이 옳다. 다른 보기의 비율이나 개수도 표의 해당 값으로 확인하면 된다.
- ① 옳음: A의 불량률은 2%이고 생산량 500개는 최댓값이다.
- ② 틀림: B는 $14 ÷ 420 \approx 3.33\%$, C는 $9 ÷ 360 = 2.5\%$다.
- ③ 틀림: C의 불량품은 9개, E는 6개다.
- ④ 틀림: D는 4%로 A보다 2%p 높다.
- ⑤ 틀림: 전체 불량률은 $51 ÷ 1{,}820 × 100 \approx 2.8\%$다.
