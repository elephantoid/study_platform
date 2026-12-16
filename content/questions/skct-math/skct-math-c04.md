---
id: skct-math-c04
topicId: skct-math
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.3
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
  at: '2026-12-17'
---

## 문제

부등식·최대최소 유형은 어떻게 푸는가?

## 해설

부등식·최대최소 유형은 먼저 무엇을 최대화하거나 최소화하는지 식으로 놓고, 예산·시간·자원 같은 제한 조건을 부등식으로 바꾸는 유형이다. 정수 조건이 있으면 가능한 정수해만 검토해야 한다. 제한이 하나라면 한 변수의 범위를 구하고, 다른 변수의 값에 따라 목적값이 어떻게 달라지는지 살핀다. 제한이 둘 이상이면 한 제한을 만족하는 후보를 찾은 뒤 나머지 제한에도 대입해 걸러낸다. 예를 들어 $x+2y\le 10$에서 $x,y$가 정수이고 $x=3$이면 $y\le 3.5$이므로 가능한 최대 $y$는 3이다. 시간 절약을 위해 목적값이 커지는 방향부터 후보를 확인하되, 경계값을 넘는지 반드시 검산한다. 함정은 부등호를 등호처럼 다루거나, 단위를 섞거나, 연속해를 정수해로 착각하는 것이다.
