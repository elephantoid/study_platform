---
id: skct-data-q02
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
- 20%
- 21%
- 22%
- 23%
- 24%
answerIndex: 3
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

다음은 지역별 2025년 판매량을 나타낸 가상 자료다. 전체 판매량 중 남부 지역 판매량의 비중은 얼마인가? (단, 전체 판매량은 표의 5개 지역 판매량의 합이다.)

| 지역 | 판매량(천 개) |
|---|---:|
| 북부 | 216 |
| 남부 | 184 |
| 동부 | 152 |
| 서부 | 136 |
| 중부 | 112 |

## 해설

정답: ④
전체 판매량은 $216+184+152+136+112=800$천 개다. 남부의 비중은 $184 ÷ 800 × 100 = 23\%$다. 같은 단위로 합산했으므로 단위 환산은 필요 없다.
- ① 20%: 남부 판매량을 전체의 5분의 1로 본 값이다.
- ② 21%: 실제 비중보다 2%p 낮다.
- ③ 22%: 실제 비중보다 1%p 낮다.
- ④ 23%: $184 ÷ 800 × 100$의 결과다.
- ⑤ 24%: 실제 비중보다 1%p 높다.
