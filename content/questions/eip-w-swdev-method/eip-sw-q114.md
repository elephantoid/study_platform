---
id: eip-sw-q114
topicId: eip-w-swdev-method
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.5.1.4
choices:
- 24개월
- 18개월
- 30개월
- 12개월
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c032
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

개발할 소프트웨어의 규모가 30,000 LOC이고, 개발자 5명의 1인당 월평균 생산성이 250 LOC이다. LOC 기법으로 산정한 개발 기간은?

## 해설

정답: ①

- ① 정답. 총 생산성은 월 5 × 250 = 1,250 LOC이므로 30,000 ÷ 1,250 = 24개월이다.
- ② 너무 짧다. 이 기간의 필요 생산성은 1인당 월 약 333 LOC다.
- ③ 너무 길다. 총 생산성 기준으로 30,000 ÷ 1,250은 30개월이 아니다.
- ④ 너무 짧다. 30,000 LOC를 5명이 12개월 동안 개발하면 1인당 월 500 LOC가 필요하다.
