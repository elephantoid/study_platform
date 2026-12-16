---
id: skct-math-q01
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.1
choices:
- 135 km
- 157.5 km
- 180 km
- 315 km
- 1,260 km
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

두 지점 P와 Q 사이의 거리는 315 km이다. 자동차 A는 P에서 시속 72 km로, 자동차 B는 Q에서 시속 54 km로 동시에 출발해 서로를 향해 달린다. 두 자동차가 만날 때까지 A가 이동한 거리는 몇 km인가?

## 해설

정답: ③

두 차가 마주 보고 달리므로 상대속력은 $72+54=126$ km/h, 만나기까지 $315÷126=2.5$시간이다. A의 이동 거리는 $72×2.5=180$ km이다.

- ① 오답. 135 km 는 B의 이동 거리($54×2.5$)다.
- ② 오답. 157.5 km 는 두 속력의 평균 63 km/h 에 2.5시간을 곱한 값이다.
- ③ 정답. 만나는 시간 2.5시간에 A의 속력만 곱했다.
- ④ 오답. 315 km 는 두 차가 함께 달린 거리의 합, 곧 두 지점 사이 거리다.
- ⑤ 오답. 1,260 km 는 상대속력을 속력의 차(18 km/h)로 잡아 시간을 17.5시간으로 구한 값이다. 마주 보고 달릴 때는 속력을 더한다.
