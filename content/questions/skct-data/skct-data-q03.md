---
id: skct-data-q03
topicId: skct-data
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.2.1.1
choices:
- 420톤
- 432톤
- 440톤
- 448톤
- 456톤
answerIndex: 2
reviewTarget:
  cardId: skct-data-c01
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

다음은 품목별 기준연도 생산량과 2024년 생산지수를 나타낸 가상 자료다. 생산지수는 2022년을 100으로 한다. 청솔 품목의 2024년 생산량은 몇 톤인가?

| 품목 | 2022년 생산량(톤) | 2024년 생산지수 |
|---|---:|---:|
| 청솔 | 320 | 137.5 |
| 해온 | 480 | 112.5 |
| 별담 | 250 | 124.0 |
| 온결 | 600 | 108.0 |

## 해설

정답: ③
기준연도 생산지수 100은 생산량 320톤에 해당한다. 따라서 2024년 생산량은 $320 × 137.5 ÷ 100 = 440$톤이다. 지수 137.5를 기준값에 곱한 뒤 100으로 나누면 된다.
- ① 420톤: 지수 131.25에 해당하는 환산값이다.
- ② 432톤: 지수 135에 해당하는 환산값이다.
- ③ 440톤: $320 × 1.375 = 440$톤이다.
- ④ 448톤: 지수 140에 해당하는 환산값이다.
- ⑤ 456톤: 지수 142.5에 해당하는 환산값이다.
