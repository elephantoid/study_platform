---
id: skct-series-c01
topicId: skct-series
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.1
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
  - 지적 P0 0·P1 1·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  at: '2026-12-17'
---

## 문제

등차·등비·계차 수열 유형은 어떻게 푸는가?

## 해설

먼저 이웃한 항의 차를 적어 등차수열인지 확인한다. 차가 일정하면 그 값을 더하거나 빼고, 일정하지 않으면 이웃한 항의 비를 살펴 등비수열인지 확인한다. 차와 비가 모두 일정하지 않을 때는 이웃한 항의 차들이 이루는 수열, 곧 계차수열이 일정하게 커지거나 일정한 비로 변하는지 본다. 예를 들어 3, 7, 13, 21, 31에서 차이는 4, 6, 8, 10으로 2씩 커지므로 다음 차는 12이고 다음 항은 43이다. 계산을 서두르기보다 차를 한 줄로 나열하면 부호 실수를 줄일 수 있다. 항이 여러 개 주어졌다면 찾은 규칙이 앞부분 몇 항에만 우연히 맞는 것이 아닌지 마지막 두세 항까지 대입해 확인한다. 차가 번갈아 바뀌거나 일정한 묶음으로 반복되면 이 유형만으로 단정하지 말고 복합 규칙 가능성도 점검한다.
