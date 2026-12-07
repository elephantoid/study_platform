---
id: eip-db-q026
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.5
choices:
- 메타데이터를 저장한다
- 사용자가 SELECT 로 내용을 조회할 수 있다
- 테이블 정의를 바꾸는 표준 방법은 사용자가 카탈로그에 UPDATE 문을 직접 실행하는 것이다
- DDL 을 실행하면 DBMS 가 내용을 자동으로 갱신한다
answerIndex: 2
reviewTarget:
  cardId: eip-db-c014
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 사전(시스템 카탈로그)에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ③

- ① 옳다. 데이터에 대한 데이터를 저장한다.
- ② 옳다. 조회는 허용된다.
- ③ 틀리다. 구조는 ALTER TABLE 같은 DDL 로 바꾸고, 사전은 그에 따라 DBMS 가 갱신한다.
- ④ 옳다.
