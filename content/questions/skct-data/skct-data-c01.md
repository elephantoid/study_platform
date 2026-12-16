---
id: skct-data-c01
topicId: skct-data
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.2.1.1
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

증감률·비중 계산 유형은 어떻게 푸는가?

## 해설

증감률은 기준값을 먼저 확인한 뒤 (변화량 ÷ 기준값) × 100으로 계산한다. 비교 시점의 값(나중 값)이 아니라 기준 시점의 값(처음 값)이 분모다. 예를 들어 80에서 92로 늘었다면 $(92-80) ÷ 80 × 100 = 15\%$다. 비중은 ‘부분 ÷ 전체’에 100을 곱한다. 표에서 전체가 행의 합인지, 열의 합인지, 특정 연도의 총합인지 문제의 기준을 먼저 표시해 두면 분모를 잘못 잡는 일을 줄일 수 있다. 시간이 부족하면 보기를 먼저 훑어 대략적인 크기를 가늠하고, 필요한 값만 골라 계산한다. 단위가 서로 다르면 먼저 맞춘다. 증감률과 비중은 분모가 달라질 수 있으므로, 계산 전에 기준값과 전체값을 각각 한 번 짚고 넘어간다.
