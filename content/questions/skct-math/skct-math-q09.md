---
id: skct-math-q09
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
- '48'
- '49'
- '50'
- '51'
- '52'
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
  - 지적 P2 1건 — 표현·난이도 지적을 반영함(반영 뒤 재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

정수 $x,y$가 $x\ge0$, $y\ge0$, $2x+3y\le23$, $x+2y\le14$를 모두 만족한다. 이때 $4x+7y$의 최댓값은 얼마인가?

## 해설

정답: ④
가능한 정수해를 확인한다. $y=0,1,2,3,4,5,6,7$일 때 두 제한을 함께 적용한 최대 $x$는 각각 $11,10,8,7,5,4,2,0$이다. 이에 따른 $4x+7y$의 최댓값은 각각 $44,47,46,49,48,51,50,49$다. 따라서 최댓값은 $y=5,x=4$일 때의 51이다. 이 조합은 $2x+3y=23$, $x+2y=14$로 두 제한을 모두 만족한다. 빠른 풀이: $4x+7y=(2x+3y)+2(x+2y)\le 23+28=51$ 이고 $(x,y)=(4,5)$ 에서 등호가 성립한다.

- ① $y=4,x=5$를 대입한 값으로, 더 큰 값인 51을 놓쳤다.
- ② $y=3,x=7$ 또는 $y=7,x=0$의 값으로, 최댓값 후보를 끝까지 비교하지 않은 경우다.
- ③ $y=6,x=2$의 값으로, $y=5,x=4$를 확인하지 않은 경우다.
- ④ $x=4,y=5$는 두 제한을 모두 만족하며 목적값이 51이다.
- ⑤ $x=6,y=4$를 대입해 얻을 수 있지만 $2x+3y=24$로 첫 번째 제한을 넘는다.
