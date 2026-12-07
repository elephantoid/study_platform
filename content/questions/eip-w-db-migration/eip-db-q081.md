---
id: eip-db-q081
topicId: eip-w-db-migration
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.1.2
choices:
- CDC(Change Data Capture)
- 전체 추출
- 반정규화
- 롤업
answerIndex: 0
reviewTarget:
  cardId: eip-db-c049
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

원천 DB 에서 마지막 추출 이후 바뀐 데이터만 골라 추출하는 기법은?

## 해설

정답: ①

- ① 정답. 로그·타임스탬프·트리거 등으로 변경분만 잡는다.
- ② 매번 모든 데이터를 꺼낸다.
- ③ 설계 기법이다.
- ④ 집계 연산이다.
