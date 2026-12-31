---
id: eip-pl-q071
topicId: eip-w-pl-server
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.3.1
choices:
- ItemReader
- Step
- Job
- JobLauncher
answerIndex: 2
reviewTarget:
  cardId: eip-pl-c005
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: Spring Batch Reference Documentation — The Domain Language of Batch (Job, Step,
    JobLauncher, ItemReader), https://docs.spring.io/spring-batch/reference/domain.html
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 2차에서 PASS (이전 회차 지적은 모두 반영)
---

## 문제

스프링 배치(Spring Batch)에서 하나의 배치 처리 전체를 나타내며, 하나 이상의 Step 으로 구성되는 단위는?

## 해설

정답: ③

- ① ItemReader 는 Step 안에서 처리할 데이터를 한 건씩 읽는 구성 요소다.
- ② Step 은 Job 을 이루는 독립된 한 단계다. 배치 처리 전체가 아니라 그 안의 한 단계다.
- ③ 정답. Job 은 배치 처리 전체를 감싸는 단위이고 Step 하나 이상으로 구성된다. Step 은 순서대로, 조건에 따라, 또는 병렬로 실행할 수 있다.
- ④ JobLauncher 는 Job 을 파라미터와 함께 실행시키는 인터페이스다. 처리 단위 자체가 아니다.
