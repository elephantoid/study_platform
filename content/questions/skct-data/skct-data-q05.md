---
id: skct-data-q05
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
- 북부 판매량은 남부보다 4만 개 많다.
- 동부의 온라인 판매 비중은 45%다.
- 서부의 수출 비중은 15%다.
- 중부 판매량은 남부의 절반이다.
- 남부의 수출 비중은 12.5%다.
answerIndex: 4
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

다음은 지역별 판매량과 판매 구성 내역을 나타낸 가상 자료다. 자료에 대한 설명으로 옳지 않은 것은? (단, 온라인 판매 비중과 수출 비중은 해당 지역 판매량에 대한 비율이다.)

| 지역 | 판매량(천 개) | 온라인 판매량(천 개) | 수출량(천 개) |
|---|---:|---:|---:|
| 북부 | 520 | 208 | 52 |
| 남부 | 480 | 192 | 72 |
| 동부 | 400 | 180 | 40 |
| 서부 | 360 | 126 | 54 |
| 중부 | 240 | 96 | 24 |

## 해설

정답: ⑤
남부의 수출 비중은 $72 ÷ 480 × 100 = 15\%$다. 따라서 12.5%라는 설명이 옳지 않다. 나머지는 표의 값을 직접 비교하거나 해당 지역 판매량으로 나누어 확인할 수 있다.
- ① 옳음: $520-480=40$(천 개), 곧 4만 개다.
- ② 옳음: $180 ÷ 400 × 100 = 45\%$다.
- ③ 옳음: $54 ÷ 360 × 100 = 15\%$다.
- ④ 옳음: $240$천 개는 $480$천 개의 절반이다.
- ⑤ 옳지 않음: 남부의 수출 비중은 12.5%가 아니라 15%다.
