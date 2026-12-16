---
id: skct-series-q05
topicId: skct-series
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.2
choices:
- '21'
- '22'
- '23'
- '24'
- '25'
answerIndex: 2
reviewTarget:
  cardId: skct-series-c02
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

$8, 31, 13, 27, 18, 23, ?$

## 해설

정답: ③
홀수 번째 항은 $8, 13, 18, ?$로 5씩 증가한다. 짝수 번째 항은 $31, 27, 23$으로 4씩 감소한다. 따라서 빈칸은 $18+5=23$이다.
- ① 21: 홀수 번째 항에 3만 더한 값이다.
- ② 22: 홀수 번째 항에 4만 더한 값이다.
- ③ 23: 홀수 번째 흐름의 다음 항이다.
- ④ 24: 홀수 번째 항에 6을 더한 값이다.
- ⑤ 25: 홀수 번째 항에 7을 더한 값이다.
