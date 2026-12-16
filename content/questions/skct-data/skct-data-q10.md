---
id: skct-data-q10
topicId: skct-data
sourceId: skct-original
type: mcq
difficulty: advanced
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.2.1.3
choices:
- '1'
- '2'
- '3'
- '4'
- '5'
answerIndex: 1
reviewTarget:
  cardId: skct-data-c03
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
  - 지적 P2 1건
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음은 가상 자료다. 지역별 2025년 매출액에 2026년 증감률을 적용해 예상 매출액을 구한 뒤, 매출액 순위가 가장 크게 상승한 지역의 순위 상승 폭을 구하라. 순위는 매출액이 큰 지역부터 1위로 매긴다.

| 지역 | 2025년 매출액(억 원) |
|---|---:|
| 가 | 480 |
| 나 | 560 |
| 다 | 420 |
| 라 | 600 |

| 지역 | 2026년 매출 증감률(%) |
|---|---:|
| 가 | +25 |
| 나 | +5 |
| 다 | +35 |
| 라 | -8 |

## 해설

정답: ②
2025년 순위는 라(600), 나(560), 가(480), 다(420) 순이다. 증감률을 적용한 2026년 예상 매출은 가 480×1.25=600, 나 560×1.05=588, 다 420×1.35=567, 라 600×0.92=552억 원이다. 새 순위는 가, 나, 다, 라 순이다. 가는 3위에서 1위로 올라 가장 크게 상승했으므로 상승 폭은 2단계다.

- ① 1 은 다 지역(4위→3위)의 상승 폭이다. 가장 크게 오른 가 지역은 2단계다.
- ② 정답. 가 지역이 3위에서 1위로 2단계 올랐다.
- ③ 3단계 오르려면 4위에서 1위가 되어야 하는데, 4위였던 다 지역은 3위에 그친다.
- ④ 지역이 4개이므로 순위 상승 폭은 최대 3이다.
- ⑤ 지역이 4개이므로 순위 상승 폭은 최대 3이다.
