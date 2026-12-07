---
id: eip-db-q008
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.1
choices:
- '1'
- '2'
- '3'
- '4'
answerIndex: 1
reviewTarget:
  cardId: eip-db-c005
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 SQL 을 실행한 뒤 `SELECT COUNT(*) FROM 상품;` 의 결과는?

```sql
CREATE TABLE 상품 (코드 INTEGER, 가격 INTEGER);
INSERT INTO 상품 VALUES (1, 1000), (2, 2500), (3, 4000), (4, 500);
DELETE FROM 상품 WHERE 가격 < 2000;
UPDATE 상품 SET 가격 = 가격 * 2 WHERE 코드 = 3;
```

## 해설

정답: ②

- ① 가격이 2000 미만인 행은 코드 1·4 두 개뿐이다.
- ② 정답. 코드 1(1000)과 4(500)가 지워지고 2·3 이 남는다. UPDATE 는 행 수를 바꾸지 않는다.
- ③ 삭제가 두 행에 적용된다.
- ④ DELETE 가 실행됐으므로 4 가 될 수 없다.
