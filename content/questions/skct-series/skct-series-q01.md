---
id: skct-series-q01
topicId: skct-series
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.1
choices:
- '25'
- '23'
- '21'
- '19'
- '17'
answerIndex: 1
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
  - 'Gemini 교차 검수 2회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 0·P1 0·P2 2 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

다음 수열의 빈칸(?)에 들어갈 수를 고르시오.

$95, 83, 71, 59, 47, 35, ?$

## 해설

정답: ②
각 항의 차이는 $-12$로 일정하다. 따라서 $35-12=23$이다.
- ① 오답. 25 는 35에서 10을 뺀 값으로 공차 −12 와 맞지 않는다.
- ② 정답. $35-12=23$.
- ③ 오답. 21 은 공차를 −14 로 잘못 읽은 값이다.
- ④ 오답. 19 는 35에서 16을 뺀 값이다.
- ⑤ 오답. 17 은 35에서 18을 뺀 값이다.
