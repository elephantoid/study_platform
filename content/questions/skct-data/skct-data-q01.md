---
id: skct-data-q01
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
- 12.0%
- 13.0%
- 15.0%
- 17.5%
- 115.0%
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
  - 지적 P0 0·P1 0·P2 2 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

다음은 품목별 생산량을 나타낸 가상 자료다. 2023년 대비 2024년 나래 품목 생산량의 증감률은 얼마인가?

| 품목 | 2023년 생산량(톤) | 2024년 생산량(톤) |
|---|---:|---:|
| 나래 | 840 | 966 |
| 다온 | 720 | 792 |
| 라온 | 1,050 | 1,092 |
| 마루 | 640 | 704 |

## 해설

정답: ③

증감률 = (비교값 − 기준값) ÷ 기준값 × 100 이다. 나래는 $966-840=126$ 톤 늘었고 기준값은 2023년 840톤이므로 $126÷840×100=15.0\%$ 다.

- ① 오답. 12.0% 는 증가량 126을 라온의 2023년 생산량 1,050으로 나눈 값이다(행 혼동).
- ② 오답. 13.0% 는 증가량을 비교 시점인 2024년 값 966으로 나눈 값(약 13.04%)이다(기준값 혼동).
- ③ 정답. $126÷840×100=15.0\%$.
- ④ 오답. 17.5% 는 증가량을 다온의 2023년 생산량 720으로 나눈 값이다(행 혼동).
- ⑤ 오답. 115.0% 는 2024년 값이 2023년의 몇 %인지($966÷840×100$)를 구한 것이다. 증감률은 여기서 100%p 를 뺀 15.0%다.
