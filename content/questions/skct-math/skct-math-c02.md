---
id: skct-math-c02
topicId: skct-math
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.2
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
  - 지적 P0 0·P1 1·P2 0 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  at: '2026-12-17'
---

## 문제

원가·정가·이익 유형은 어떻게 푸는가?

## 해설

원가, 정가, 판매가는 서로 다른 기준값이므로 어느 금액을 기준으로 한 비율인지 먼저 표시한다. 정가를 원가보다 r% 높게 정했다면 정가=원가×(1+r/100)이고, 정가에서 d% 할인해 팔았다면 판매가=정가×(1−d/100)이다. 따라서 할인 후 이익률은 (판매가−원가)÷원가×100으로 구한다. 예를 들어 원가가 100이고 정가가 20% 높으며 정가에서 10% 할인하면 판매가는 108, 이익률은 원가 기준 8%다. 비율을 더하거나 빼서 한 번에 계산하면 기준이 달라 생기는 오차가 난다. 할인율은 정가 기준이고 이익률은 보통 원가 기준임을 식 옆에 적어 두면 함정을 피할 수 있다. 마지막에는 판매가가 원가보다 큰지 확인해 이익과 손해의 부호도 점검한다.
