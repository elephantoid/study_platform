---
id: eip-db-c006
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.2
reviewTarget:
  cardId: eip-db-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DCL 의 GRANT·REVOKE 는 어떻게 쓰고, WITH GRANT OPTION 과 CASCADE 는 무엇을 뜻하는가?

## 해설

**DCL(Data Control Language)** 은 권한과 트랜잭션을 제어한다. 권한 명령은 다음 두 가지다.

```sql
GRANT SELECT, UPDATE ON 직원 TO kim WITH GRANT OPTION;
REVOKE UPDATE ON 직원 FROM kim CASCADE;
```

- `GRANT 권한 ON 객체 TO 사용자`: 권한을 준다. `WITH GRANT OPTION` 을 붙이면 받은 사람이 **그 권한을 다시 남에게 줄 수 있다**.
- `REVOKE 권한 ON 객체 FROM 사용자`: 권한을 회수한다. `CASCADE` 는 그 사용자가 다른 사람에게 재부여한 권한까지 **연쇄로** 회수한다. `GRANT OPTION FOR` 를 붙이면 권한은 두고 재부여 권한만 회수한다.
- 역할(ROLE)을 만들어 권한을 묶어 준 뒤 사용자에게 역할을 부여하면 관리가 쉽다.
- 키워드 방향에 주의한다: GRANT 는 **TO**, REVOKE 는 **FROM** 이다.

교재에 따라 `COMMIT`·`ROLLBACK`·`SAVEPOINT` 같은 트랜잭션 제어문(TCL)을 DCL 에 함께 묶기도 한다.
