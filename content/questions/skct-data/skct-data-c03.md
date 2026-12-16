---
id: skct-data-c03
topicId: skct-data
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.2.1.3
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
  at: '2026-12-17'
---

## 문제

복수 자료 연계 계산 유형은 어떻게 푸는가?

## 해설

복수 자료 연계 계산은 표마다 필요한 항목을 찾아 하나의 계산식으로 결합하는 유형이다. 먼저 질문에서 구할 값과 단위를 확인하고, 각 표에서 지역·연도·대상처럼 공통으로 연결할 기준을 찾는다. 총량은 대상별 값의 곱을 합산하고, 비율은 분모가 되는 규모를 가중치로 삼아 계산한다. 예를 들어 지역별 인구와 1인당 소비액으로 전체 소비액을 구할 때는 지역별 인구×1인당 소비액을 각각 계산해 더한다. 비율을 단순 평균하거나 표의 행 순서만 믿으면 오답이 되기 쉽다. 표를 옮겨 적을 때 단위를 함께 적고, 계산 뒤에는 결과의 단위와 대략적인 크기를 점검한다. 시간이 부족하면 필요한 행만 식에 먼저 대입하고, 선택지의 자릿수와 단위로 계산 실수를 걸러낸다.
