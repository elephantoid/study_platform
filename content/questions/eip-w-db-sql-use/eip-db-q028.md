---
id: eip-db-q028
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.2
choices:
- 수백만 행 중 몇 행만 고르는 조건에 자주 쓰이는 열
- 조인에 자주 쓰이는 외래키 열
- 삽입·수정이 매우 잦고 조회는 드문 로그 테이블
- 범위 검색이 잦은 날짜 열
answerIndex: 2
reviewTarget:
  cardId: eip-db-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인덱스를 만드는 것이 오히려 불리한 경우는?

## 해설

정답: ③

- ① 선택도가 좋은 조건 열은 인덱스의 대표적인 대상이다.
- ② 조인 성능을 높인다.
- ③ 정답. 조회가 드물어 검색 이점은 작고, 삽입과 인덱스 키 변경마다 인덱스도 고쳐야 하므로 쓰기 비용이 늘어난다.
- ④ B+트리는 범위 검색에 강하다.
