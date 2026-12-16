---
id: skct-math-q10
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: advanced
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.3
choices:
- '42'
- '44'
- '45'
- '46'
- '48'
answerIndex: 3
reviewTarget:
  cardId: skct-math-c04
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
  - 지적 P2 0건
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

공장에서 제품 A와 B를 생산한다. A 한 개는 기계 3시간과 원료 1단위를, B 한 개는 기계 2시간과 원료 2단위를 사용한다. 하루에 기계는 18시간, 원료는 10단위까지 쓸 수 있다. A와 B의 생산량은 각각 0 이상의 정수이고, 개당 이익은 A가 7만 원, B가 6만 원이다. 하루 최대 이익은 몇 만 원인가?

## 해설

정답: ④
A를 $x$개, B를 $y$개 생산하면 $3x+2y\le18$, $x+2y\le10$이고 이익은 $7x+6y$만 원이다. 가능한 정수 조합을 살피면 $y=0,1,2,3,4,5$일 때 최대 이익은 각각 42, 41, 40, 46, 38, 30이다. 따라서 $x=4,y=3$일 때 46만 원으로 최대다. 이 조합은 기계 18시간과 원료 10단위를 사용해 두 제한을 모두 만족한다.
- ① A만 6개 생산한 이익으로, B를 섞는 조합을 확인하지 않았다.
- ② $(x,y)=(2,5)$의 이익은 44지만 기계 16시간, 원료 12단위라 원료 제한을 넘는다.
- ③ $(x,y)=(3,4)$의 이익은 45지만 원료를 11단위 써서 제한을 넘는다.
- ④ $(4,3)$은 두 자원 제한을 모두 만족하며 이익이 46만 원이다.
- ⑤ $(6,1)$의 이익은 48이지만 기계를 20시간 써서 기계 제한을 넘는다.
