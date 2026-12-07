---
id: eip-db-q062
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.2
choices:
- 자주 함께 조회되는 데이터를 같은 블록에 모아 I/O 를 줄인다
- 클러스터드 인덱스는 행을 키 순서대로 저장해 범위 검색에 유리하다
- 입력·수정이 잦은 테이블일수록 클러스터링 효과가 커진다
- 테이블 하나에 클러스터드 인덱스는 하나만 만들 수 있다
answerIndex: 2
reviewTarget:
  cardId: eip-db-c035
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 클러스터링에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ③

- ① 옳다.
- ② 옳다.
- ③ 틀리다. 물리 순서를 유지해야 하므로 쓰기가 잦으면 오히려 성능이 떨어진다.
- ④ 옳다. 행의 물리 순서는 하나뿐이다.
