---
id: eip-db-q009
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.2
choices:
- GRANT SELECT ON 고객 TO kim WITH GRANT OPTION;
- GRANT SELECT ON 고객 FROM kim CASCADE;
- REVOKE SELECT ON 고객 TO kim WITH GRANT OPTION;
- GRANT SELECT TO kim ON 고객 CASCADE;
answerIndex: 0
reviewTarget:
  cardId: eip-db-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

사용자 kim 에게 고객 테이블의 조회 권한을 주고, kim 이 이 권한을 다른 사용자에게 다시 줄 수 있게 하는 SQL 은?

## 해설

정답: ①

- ① 정답. `GRANT … ON … TO … WITH GRANT OPTION` 이다.
- ② GRANT 는 `FROM` 이 아니라 `TO` 를 쓰고, `CASCADE` 는 회수에 쓰는 옵션이다.
- ③ REVOKE 는 권한 회수 명령이다.
- ④ 객체(`ON`)가 대상 사용자(`TO`)보다 먼저 온다.
