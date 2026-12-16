---
id: skct-math-q03
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.1
choices:
- 4일
- 6일
- 8일
- 10일
- 12일
answerIndex: 2
reviewTarget:
  cardId: skct-math-c01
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

A가 혼자 하면 어떤 일을 12일 만에 끝내고, B가 혼자 하면 18일 만에 끝낸다. 두 사람이 함께 4일간 일한 뒤 A가 빠졌다. B가 남은 일을 혼자 마치는 데 걸리는 시간은 며칠인가?

## 해설

정답: ③

전체 일을 1로 두면 하루 작업량은 A $\frac{1}{12}$, B $\frac{1}{18}$, 함께 $\frac{5}{36}$ 이다. 4일 동안 $\frac{20}{36}=\frac{5}{9}$ 를 했으므로 남은 일은 $\frac{4}{9}=\frac{8}{18}$, B 혼자 8일이 걸린다.

- ① 오답. 4일이면 B는 $\frac{4}{18}$ 만 해서 남은 $\frac{8}{18}$ 에 못 미친다.
- ② 오답. 6일이면 $\frac{6}{18}$ 으로 역시 모자란다.
- ③ 정답. $\frac{4}{9}÷\frac{1}{18}=8$ 일.
- ④ 오답. 10일이면 $\frac{10}{18}$ 으로 남은 일보다 많다.
- ⑤ 오답. 12일이면 $\frac{12}{18}$ 로 남은 일보다 많다.
