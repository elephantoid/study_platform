---
id: eip-db-q001
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.1
choices:
- 데이터 변경 이벤트가 발생하면 DBMS 가 자동으로 실행한다
- 행 단위 UPDATE 트리거에서는 OLD 로 변경 전 값을, NEW 로 변경 후 값을 참조할 수 있다
- 트리거 본문에서 COMMIT 으로 트랜잭션을 확정하는 것이 일반적인 설계이다
- 감사 로그 기록이나 파생 값 자동 갱신에 쓸 수 있다
answerIndex: 2
reviewTarget:
  cardId: eip-db-c001
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

트리거에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ③

- ① 옳다. 호출 없이 이벤트로 실행되는 것이 트리거의 정의다.
- ② 옳다. UPDATE 는 바뀌기 전후 행이 모두 있으므로 `OLD`·`NEW` 를 함께 쓴다(INSERT 는 `NEW` 만, DELETE 는 `OLD` 만 의미가 있다).
- ③ 틀리다. 트리거는 호출한 SQL 문의 트랜잭션 안에서 돌므로 보통 TCL(COMMIT·ROLLBACK)을 쓸 수 없다.
- ④ 옳다. 대표적인 용도다.
