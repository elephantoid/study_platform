---
id: skct-data-q08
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
- '9.2'
- '9.5'
- '9.8'
- '10.5'
- '19.0'
answerIndex: 2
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

다음은 가상 자료다. 2024년과 2025년의 매출액 및 영업이익률을 이용해 두 해를 합산한 영업이익률(%)은 얼마인가? 매출액 단위는 억 원이다.

| 연도 | 매출액(억 원) |
|---|---:|
| 2024 | 240 |
| 2025 | 360 |

| 연도 | 영업이익률(%) |
|---|---:|
| 2024 | 8 |
| 2025 | 11 |

## 해설

정답: ③
각 연도의 영업이익은 매출액에 영업이익률을 곱해 구한다. 2024년은 240×0.08=19.2억 원, 2025년은 360×0.11=39.6억 원이다. 합산 영업이익은 58.8억 원, 합산 매출은 600억 원이므로 통합 영업이익률은 58.8÷600×100=9.8%다.

- ① 9.2 는 매출 가중치를 뒤바꿔 $(8×360+11×240)÷600$ 으로 계산한 값이다.
- ② 9.5 는 두 해 영업이익률을 단순 평균한 값이다. 매출 규모가 달라 가중 평균해야 한다.
- ③ 정답. 합산 영업이익 58.8억 원 ÷ 합산 매출 600억 원.
- ④ 10.5% 라면 합산 영업이익이 63억 원이어야 하지만 실제는 58.8억 원이다.
- ⑤ 19.0 은 두 해 영업이익률을 더한 값이다.
