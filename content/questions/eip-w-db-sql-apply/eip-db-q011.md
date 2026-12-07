---
id: eip-db-q011
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.3
choices:
- '2'
- '3'
- '4'
- '5'
answerIndex: 2
reviewTarget:
  cardId: eip-db-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 쿼리를 실행했을 때 '정' 행의 r 값은?

```sql
CREATE TABLE 점수 (이름 TEXT, 점수 INTEGER);
INSERT INTO 점수 VALUES ('갑', 90), ('을', 80), ('병', 80), ('정', 70);
SELECT 이름, RANK() OVER (ORDER BY 점수 DESC) AS r FROM 점수;
```

## 해설

정답: ③

- ① '정' 앞에 점수가 더 높은 행이 셋이므로 2가 될 수 없다.
- ② DENSE_RANK(1, 2, 2, 3)의 결과다. RANK 는 동점 다음 번호를 건너뛴다.
- ③ 정답. RANK 는 갑 1, 을·병 2, 그다음은 3을 건너뛰고 '정' 4다.
- ④ 앞에 행이 셋뿐이므로 5가 될 수 없다.
