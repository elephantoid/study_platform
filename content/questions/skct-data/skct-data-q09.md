---
id: skct-data-q09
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
- '2.55'
- '2.59'
- '2.60'
- '2.78'
- '7.65'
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
  - 지적 P2 1건 — 표현·난이도 지적을 반영함(반영 뒤 재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음은 가상 자료다. 세 공장의 생산량과 불량률을 이용해 전체 생산량에서 불량품이 차지하는 비율을 구하라. 비율(%)은 소수 셋째 자리에서 반올림한다.

| 공장 | 생산량(개) |
|---|---:|
| 가 | 12,500 |
| 나 | 9,600 |
| 다 | 8,000 |

| 공장 | 불량률(%) |
|---|---:|
| 가 | 2.4 |
| 나 | 3.75 |
| 다 | 1.5 |

## 해설

정답: ②
공장별 불량품 수는 가 12,500×0.024=300개, 나 9,600×0.0375=360개, 다 8,000×0.015=120개다. 전체 불량품은 780개이고 전체 생산량은 12,500+9,600+8,000=30,100개다. 따라서 불량률은 780÷30,100×100≈2.59136%이므로 소수 둘째 자리까지 2.59다.
- ① 불량률 세 개를 단순 평균해 생산량 차이를 무시한 값이다.
- ② 불량품 합계를 전체 생산량으로 나누어 반올림한 값이다.
- ③ 전체 생산량을 30,000개로 잘못 더해 계산한 값이다.
- ④ 2.78 은 나 공장의 불량률을 4.35%로 잘못 읽은 값이다($9,600×0.0435=417.6$).
- ⑤ 공장별 불량률을 합산해 전체 불량률로 착각한 값이다.
