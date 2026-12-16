---
id: skct-data-q07
topicId: skct-data
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.2.1.3
choices:
- 6,212
- 6,548
- 6,667
- 6,716
- 6,812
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

다음은 가상 자료다. 지역별 인구와 1인당 월 소비액을 바탕으로 세 지역의 월 소비액 합계는 얼마인가? 인구 단위는 천 명, 1인당 소비액 단위는 천 원이며, 답의 단위는 백만 원이다.

| 지역 | 인구(천 명) |
|---|---:|
| 동부 | 84 |
| 서부 | 65 |
| 남부 | 51 |

| 지역 | 1인당 월 소비액(천 원) |
|---|---:|
| 동부 | 32 |
| 서부 | 28 |
| 남부 | 40 |

## 해설

정답: ②
지역별 인구에 1인당 소비액을 곱하면 각 지역의 월 소비액(백만 원)이 된다. 동부는 84×32=2,688, 서부는 65×28=1,820, 남부는 51×40=2,040이다. 합계는 2,688+1,820+2,040=6,548이다.

- ① 6,212 는 동부의 1인당 소비액을 서부 값 28로 잘못 읽은 값이다($84×28=2,352$).
- ② 정답. 지역별 인구×1인당 소비액을 더했다.
- ③ 6,667 은 1인당 소비액을 단순 평균($\frac{32+28+40}{3}$)해 총인구 200(천 명)에 곱한 값이다. 지역별 인구가 달라 가중해야 한다.
- ④ 6,716 은 서부와 남부의 1인당 소비액을 바꿔 읽은 값이다.
- ⑤ 6,812 는 동부와 남부의 1인당 소비액을 바꿔 읽은 값이다.
