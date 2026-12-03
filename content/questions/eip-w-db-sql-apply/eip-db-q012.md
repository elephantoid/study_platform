---
id: eip-db-q012
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.3
choices:
- RANK
- DENSE_RANK
- ROW_NUMBER
- NTILE
answerIndex: 2
reviewTarget:
  cardId: eip-db-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

함수 인자 없이, 파티션의 행 수나 정렬값의 동점 여부와 관계없이 각 행에 1부터 겹치지 않는 연속 번호를 매기는 윈도우 함수는?

## 해설

정답: ③

- ① 동점에 같은 순위를 주고 다음 번호를 건너뛴다(1,1,3).
- ② 동점에 같은 순위를 주고 건너뛰지 않는다(1,1,2).
- ③ 정답. 행마다 고유한 일련번호를 준다.
- ④ 행을 n 개 버킷으로 나눠 버킷 번호를 준다. 버킷 하나에 여러 행이 들어가면 번호가 겹친다.
