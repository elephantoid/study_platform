---
id: skct-math-c01
topicId: skct-math
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.1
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
  - 지적 P0 0·P1 0·P2 0 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  at: '2026-12-17'
---

## 문제

속력·농도·작업량 유형은 어떻게 푸는가?

## 해설

세 유형 모두 ‘단위량당 양’을 먼저 구하고, 문제의 조건에 맞게 더하거나 빼는 것이 핵심이다. 속력은 거리=속력×시간으로 놓고, 마주 오거나 따라가는 상황에서는 상대속력을 쓴다. 농도는 용질의 양=전체 용액의 양×농도로 바꾸어 용질량을 보존한다. 작업량은 전체 일을 1로 두고 하루 작업량을 계산해 합산한다. 예를 들어 A가 하루에 일의 1/6, B가 1/9을 하면 함께 하는 하루 작업량은 5/18이다. 시간 절약을 위해 먼저 단위를 통일하고, 구하는 양을 x로 두어 식 하나로 정리한다. 혼합 후 농도는 농도끼리 단순 평균하지 말고 용질량을 합산해야 하며, 함께 일한 시간과 남은 일을 처리한 시간을 구분해야 한다.
