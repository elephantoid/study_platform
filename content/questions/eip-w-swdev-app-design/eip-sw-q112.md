---
id: eip-sw-q112
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.1.6
choices:
- 교환적 응집도
- 절차적 응집도
- 논리적 응집도
- 시간적 응집도
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c017
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

한 모듈의 여러 기능이 같은 자료를 다루지만, 기능들이 수행되는 순서나 시간적 연관성은 없는 경우의 응집도는?

## 해설

정답: ①

- ① 정답. 교환적 응집도는 같은 입력 자료나 출력 자료를 다루는 기능들이 한 모듈에 모인 경우다.
- ② 절차적 응집도는 기능들이 정해진 수행 순서에 따라 처리되는 경우다.
- ③ 논리적 응집도는 논리적으로 비슷한 여러 기능을 하나의 모듈에 모은 경우다.
- ④ 시간적 응집도는 초기화나 종료처럼 같은 시점에 수행되는 기능을 모은 경우다.
