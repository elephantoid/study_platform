---
id: eip-db-q004
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.3
choices:
- 반환값 없이 OUT 파라미터만으로 결과를 돌려준다
- SELECT 문의 컬럼 목록이나 WHERE 절 안에서 식처럼 호출할 수 있다
- 테이블에 데이터가 바뀌면 자동으로 실행된다
- CALL 문으로만 실행할 수 있다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c003
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

사용자 정의 함수의 특징으로 옳은 것은?

## 해설

정답: ②

- ① 반환값 없이 OUT 파라미터로만 결과를 내는 것은 주로 저장 프로시저의 방식이다. 함수는 RETURN 값을 돌려준다.
- ② 정답. 함수는 값을 하나 돌려주므로 SQL 문 안의 식으로 쓸 수 있다.
- ③ 트리거의 특징이다.
- ④ `CALL` 로 단독 호출하는 것은 프로시저다.
