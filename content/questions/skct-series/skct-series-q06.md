---
id: skct-series-q06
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
- 7/128
- 7/144
- 7/160
- 7/192
- 8/192
answerIndex: 3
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
  - 지적 P0 0·P1 0·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

다음 수열의 빈칸(?)에 들어갈 수를 고르시오.

$\frac{1}{3}, \frac{2}{6}, \frac{3}{12}, \frac{4}{24}, \frac{5}{48}, \frac{6}{96}, ?$

## 해설

정답: ④
분자는 $1,2,3,4,5,6$으로 1씩 늘고, 분모는 $3,6,12,24,48,96$으로 두 배씩 커진다. 다음 분수는 $\frac{7}{192}$이다.
- ① $\frac{7}{128}$: 분모를 두 배로 이어 간 값이 아니다.
- ② $\frac{7}{144}$: 분모에 48을 더해 이어 간 값이다.
- ③ $\frac{7}{160}$: 분모에 64를 더해 이어 간 값이다.
- ④ $\frac{7}{192}$: 분자 증가와 분모의 두 배 규칙을 모두 적용한 값이다.
- ⑤ $\frac{8}{192}$: 분모는 맞지만 분자를 1 늘리는 규칙에서 벗어난다.
