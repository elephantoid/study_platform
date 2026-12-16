---
id: skct-series-c02
topicId: skct-series
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.2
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
  - 지적 P0 0·P1 0·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  at: '2026-12-17'
---

## 문제

피보나치형·홀짝 교대·군수열·분수 등 복합 규칙 수열은 어떻게 푸는가?

## 해설

한 가지 규칙으로 설명되지 않으면 항을 홀수 번째와 짝수 번째로 나누거나, 일정한 개수씩 묶어 각각의 흐름을 살펴본다. 피보나치형은 앞의 두 항을 더하거나 정해진 연산을 한 결과가 다음 항이 되는지 확인한다. 분수 수열은 분자와 분모를 분리해 차이, 비, 반복 규칙을 찾는 편이 빠르다. 예를 들어 분자가 2, 3, 5, 8로 앞 두 항의 합이 되고 분모가 5, 10, 20, 40으로 두 배씩 커지면 두 흐름을 따로 이어 간다. 약분 때문에 흐름이 끊겨 보이면 약분 전 형태로 되돌려 본다(예: 1/4 을 5/20 으로). 군수열은 묶음마다 항의 개수나 규칙이 바뀌는지 확인하고, 묶음 경계에 빗금을 그어 두면 놓치지 않는다. 규칙 후보를 찾은 뒤에는 이미 주어진 항 전체에 대입해 맞는지 검산한다. 몇 항만 우연히 설명하는 규칙을 고르지 않는 것이 핵심이다.
