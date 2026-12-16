---
id: skct-data-q04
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
- 2022년 대비 2023년 생산량 증가율은 12.5%다.
- 2023년 대비 2024년 생산량 증가율은 수출량 증가율보다 낮다.
- 2024년 수출량은 생산량의 25%다.
- 2025년 수출량은 생산량의 30%를 넘는다.
- 2022년 대비 2025년 생산량은 30% 증가했다.
answerIndex: 1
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

다음은 연도별 생산량과 수출량을 나타낸 가상 자료다. 자료에 대한 설명으로 옳은 것은?

| 연도 | 생산량(천 톤) | 수출량(천 톤) |
|---|---:|---:|
| 2022 | 360 | 90 |
| 2023 | 400 | 100 |
| 2024 | 440 | 115 |
| 2025 | 484 | 127 |

## 해설

정답: ②
2023년 대비 2024년 생산량 증가율은 $(440-400) ÷ 400 × 100 = 10\%$다. 같은 기간 수출량 증가율은 $(115-100) ÷ 100 × 100 = 15\%$이므로 생산량 증가율이 더 낮다.
- ① 틀림: 생산량 증가율은 $40 ÷ 360 × 100 \approx 11.1\%$다.
- ② 옳음: 10%는 15%보다 낮다.
- ③ 틀림: $115 ÷ 440 × 100 \approx 26.1\%$다.
- ④ 틀림: $127 ÷ 484 × 100 \approx 26.2\%$로 30%를 넘지 않는다.
- ⑤ 틀림: 생산량 증가율은 $124 ÷ 360 × 100 \approx 34.4\%$다.
