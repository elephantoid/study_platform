---
id: skct-math-c03
topicId: skct-math
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.2.1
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

경우의 수·확률 유형은 어떻게 푸는가?

## 해설

먼저 순서가 결과에 영향을 주는지 확인한다. 순서를 따지지 않고 몇 명을 뽑는다면 조합, 순서나 자리를 구별한다면 순열을 사용한다. ‘함께 뽑히면 안 된다’처럼 특정 경우를 빼는 조건이 있으면 전체 경우의 수에서 조건을 어기는 경우의 수를 빼는 방식이 빠르다. 확률은 그 사건이 일어나는 경우의 수를 전체 경우의 수로 나눈다. 예를 들어 주머니에서 두 개를 차례로 뽑되 되돌려 놓지 않는다면 첫 번째 추출 뒤 전체 개수가 바뀌므로 분모가 달라진다. 같은 색 두 개처럼 결과가 겹치지 않는 사건은 색별 경우를 더한 뒤 전체 경우로 나눈다. ‘적어도 하나’는 여사건을 쓰면 계산이 짧아질 수 있다. 마지막으로 확률이 0과 1 사이인지, 기약분수로 약분했는지 확인하고 순서를 중복해서 세지 않았는지 점검한다.
