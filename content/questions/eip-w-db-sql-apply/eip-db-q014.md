---
id: eip-db-q014
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.4
choices:
- 4,4,75.0
- 4,2,150.0
- 2,2,150.0
- 4,2,75.0
answerIndex: 1
reviewTarget:
  cardId: eip-db-c008
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

SQLite 에서 다음 SQL 을 실행할 때 마지막 SELECT 가 돌려주는 문자열은?

```sql
CREATE TABLE 주문 (번호 INTEGER, 금액 INTEGER);
INSERT INTO 주문 VALUES (1, 100), (2, NULL), (3, 200), (4, NULL);
SELECT COUNT(*) || ',' || COUNT(금액) || ',' || AVG(금액) FROM 주문;
```

## 해설

정답: ②

- ① COUNT(금액) 과 AVG 는 NULL 을 빼고 계산한다.
- ② 정답. 전체 4행, 금액이 있는 행 2개, 평균은 (100+200)/2 = 150 이다.
- ③ COUNT(*) 는 NULL 이 있는 행도 센다.
- ④ AVG 는 NULL 행을 분모에 넣지 않는다. 75 는 300/4 로 잘못 계산한 값이다.

SQLite 기준으로 결과를 문자열로 이어 붙였다. AVG 는 실수로 계산된다.
