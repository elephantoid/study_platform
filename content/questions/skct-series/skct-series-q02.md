---
id: skct-series-q02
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
- '72'
- '68'
- '64'
- '60'
- '56'
answerIndex: 2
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
  - 'Gemini 교차 검수 3회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 0·P1 2·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

다음 수열의 빈칸(?)에 들어갈 수를 고르시오.

$729, 486, 324, 216, 144, 96, ?$

## 해설

정답: ③

이웃한 항의 비가 $486÷729=\frac{2}{3}$ 로 일정한 등비수열이다. 따라서 $96×\frac{2}{3}=64$ 이다.

- ① 오답. 72 는 $96×\frac{3}{4}$ 로 공비가 다르다.
- ② 오답. 68 은 $96×\frac{2}{3}$ 보다 4 크다.
- ③ 정답. $96×\frac{2}{3}=64$.
- ④ 오답. 60 은 $96×\frac{5}{8}$ 이다.
- ⑤ 오답. 56 은 $96×\frac{7}{12}$ 이다.
