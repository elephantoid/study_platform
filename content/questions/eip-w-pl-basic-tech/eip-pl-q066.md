---
id: eip-pl-q066
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.3
choices:
- 새 작업이 도착하면 현재 실행 중인 작업과 남은 실행 시간을 비교해 더 짧은 작업을 실행할 수 있다.
- 각 작업의 도착 순서만으로 실행 순서를 결정한다.
- 작업이 실행을 시작하면 종료될 때까지 다른 작업이 CPU를 사용할 수 없다.
- 모든 작업에 같은 시간 할당량을 주고 준비 큐 순서대로 CPU를 번갈아 할당한다.
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c020
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '2차 재검수: Gemini 1차 지적 반영본 확인 (Gemini 주간 한도로 코디네이터 결정에 따라 Sonnet)'
  at: '2026-12-17'
---

## 문제

CPU 스케줄링 방식 중 SRTF에 대한 설명으로 옳은 것은?

## 해설

정답: ①

- ① 정답. SRTF는 남은 실행 시간이 가장 짧은 작업을 선택하며, 더 짧은 작업이 도착하면 선점할 수 있다.
- ② 도착 순서만 따르는 것은 FCFS 방식에 가깝다.
- ③ 비선점 방식(FCFS, SJF 등)의 설명이다. SRTF는 선점형이다.
- ④ 라운드 로빈의 설명이다. SRTF는 시간 할당량이 아니라 남은 실행 시간으로 고른다.
