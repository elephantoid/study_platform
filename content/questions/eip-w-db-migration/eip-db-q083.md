---
id: eip-db-q083
topicId: eip-w-db-migration
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.2.1
choices:
- 원천 데이터를 지우기 위해
- 소요 시간과 오류를 미리 측정해 본 전환이 정해진 시간 안에 끝날지 확인하기 위해
- 목표 DB 의 백업을 생략하기 위해
- 정규화를 다시 하기 위해
answerIndex: 1
reviewTarget:
  cardId: eip-db-c051
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

본 전환에 앞서 같은 절차로 여러 번 시험 전환을 하는 가장 중요한 이유는?

## 해설

정답: ②

- ① 원천 데이터는 원복을 위해 보존한다.
- ② 정답. 모의 전환(리허설)의 목적이다.
- ③ 백업은 원복 계획에 필요하다.
- ④ 전환 리허설과 무관하다.
