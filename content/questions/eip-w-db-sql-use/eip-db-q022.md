---
id: eip-db-q022
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.3
choices:
- 활동(Active)
- 부분 완료(Partially Committed)
- 완료(Committed)
- 철회(Aborted)
answerIndex: 1
reviewTarget:
  cardId: eip-db-c012
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

트랜잭션의 마지막 연산까지 실행했지만 아직 커밋하지 않은 상태는?

## 해설

정답: ②

- ① 연산을 실행하는 중인 상태다.
- ② 정답. 마지막 연산을 실행한 직후, 커밋 직전 상태다.
- ③ 커밋까지 끝난 상태다.
- ④ 실패해 롤백된 상태다.
