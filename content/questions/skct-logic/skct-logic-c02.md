---
id: skct-logic-c02
topicId: skct-logic
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.2.1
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
  at: '2026-12-17'
---

## 문제

배치·진실과 거짓 유형은 어떻게 푸는가?

## 해설

자리 배치는 조건을 고정 조건과 상대 조건으로 나누어 적는다. ‘맨 끝’, ‘바로 오른쪽’, ‘왼쪽 어딘가’는 서로 다른 조건이므로 기호를 구분하고, 가장 제약이 강한 조건부터 자리에 대입한다. 남은 자리가 적을수록 경우를 빠르게 걸러낼 수 있다. 예를 들어 A가 맨 끝이고 B가 A의 바로 오른쪽이면 A는 맨 왼쪽, B는 그 옆자리로 확정되므로 두 자리를 먼저 채우고 나머지를 배치한다. 진실·거짓 문항은 가능한 후보나 배치를 하나씩 가정한 뒤, 각 진술을 사실과 대조해 참·거짓을 표시한다. ‘참인 진술이 정확히 하나’ 같은 조건은 마지막에 개수를 세어야 한다. 급하게 말의 내용만 읽고 참이라고 판단하거나, ‘바로’라는 조건을 단순한 선후 조건으로 약화하는 실수가 잦다. 경우가 적으면 표를 만들어 후보별 결과를 나란히 비교하면 검산이 쉽다.
