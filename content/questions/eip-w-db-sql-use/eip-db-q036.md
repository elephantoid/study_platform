---
id: eip-db-q036
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.5
choices:
- '1'
- '2'
- '3'
- '4'
answerIndex: 1
reviewTarget:
  cardId: eip-db-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 쿼리의 결과는?

```sql
CREATE TABLE 학생 (이름 TEXT, 점수 INTEGER);
INSERT INTO 학생 VALUES ('갑', 50), ('을', 70), ('병', 90), ('정', 60);
SELECT COUNT(*) FROM 학생 WHERE 점수 > (SELECT AVG(점수) FROM 학생);
```

## 해설

정답: ②

- ① 평균보다 큰 점수는 하나가 아니다.
- ② 정답. 평균은 (50+70+90+60)/4 = 67.5 이고, 그보다 큰 것은 70 과 90 두 개다.
- ③ 60 은 평균보다 작다.
- ④ 모든 행이 평균보다 클 수는 없다.
