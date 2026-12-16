---
id: skct-series-q03
topicId: skct-series
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.1
choices:
- '76'
- '77'
- '78'
- '79'
- '80'
answerIndex: 3
reviewTarget:
  cardId: skct-series-c01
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
  - 지적 P0 0·P1 0·P2 0 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

다음 수열의 빈칸(?)에 들어갈 수를 고르시오.

$4, 9, 17, 28, 42, 59, ?$

## 해설

정답: ④
이웃한 항의 차이는 $5, 8, 11, 14, 17$로 3씩 커진다. 다음 차이는 20이므로 $59+20=79$이다.
- ① 76: 마지막 차이를 17로 반복한 값이다.
- ② 77: 다음 차이를 18로 잘못 이어 간 값이다.
- ③ 78: 다음 차이를 19로 잘못 이어 간 값이다.
- ④ 79: 다음 차이 20을 더한 값이다.
- ⑤ 80: 다음 차이를 21로 잘못 이어 간 값이다.
