---
id: skct-series-c03
topicId: skct-series
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.3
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

군수열·묶음 규칙 유형은 어떻게 푸는가?

## 해설

먼저 수열을 2개나 3개 단위로 끊어 묶음별 모양을 비교한다. 각 묶음에서 같은 자리에 있는 항끼리 비교하면 첫째 수의 증가량, 둘째 수의 증가량처럼 묶음 바깥의 규칙이 보인다. 그다음 묶음 안에서 곱, 합, 차 등 항 사이의 관계를 확인한다. 예를 들어 (1, 4, 5), (3, 2, 5), (6, 1, 7)이라면 묶음 밖 규칙은 보이지 않지만 셋째 수가 앞 두 수의 합이다. 묶음 길이가 늘어나는 수열은 먼저 묶음의 경계를 표시하고, 1개·2개·3개씩 묶이는지 확인한다. 세 수열이 번갈아 나오는 경우에는 항을 3칸 간격으로 나눠 각 수열을 따로 본다. 전체 항을 한 번에 설명하려 하지 말고, 후보 규칙으로 주어진 항을 모두 재현해 규칙이 맞는지 검산한다. 묶음 안 연산 규칙과 묶음 사이 같은 자리 항의 증감 규칙이 모든 묶음에서 일관되게 성립하는지 검산한다.
