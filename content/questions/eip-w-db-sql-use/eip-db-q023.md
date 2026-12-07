---
id: eip-db-q023
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.3
choices:
- '1'
- '2'
- '3'
- '4'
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

다음을 차례로 실행한 뒤 `SELECT COUNT(*) FROM 로그;` 의 결과는?

```sql
CREATE TABLE 로그 (id INTEGER);
BEGIN;
INSERT INTO 로그 VALUES (1);
SAVEPOINT sp1;
INSERT INTO 로그 VALUES (2);
INSERT INTO 로그 VALUES (3);
ROLLBACK TO sp1;
INSERT INTO 로그 VALUES (4);
COMMIT;
```

## 해설

정답: ②

- ① 저장점 이후에 넣은 4 는 롤백 뒤에 들어가 커밋된다.
- ② 정답. 1 은 저장점 전이라 남고, 2·3 은 저장점까지 되돌려 사라지며, 4 가 들어가 커밋된다. 1 과 4 두 행이다.
- ③ ROLLBACK TO 가 2·3 을 취소했다.
- ④ 일부 삽입이 취소되었다.
