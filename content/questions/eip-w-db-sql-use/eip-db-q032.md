---
id: eip-db-q032
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.4
choices:
- '3'
- '4'
- '5'
- '6'
answerIndex: 1
reviewTarget:
  cardId: eip-db-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

마지막 SELECT 가 돌려주는 COUNT(*) 값(LEFT JOIN 결과의 행 수)은?

```sql
CREATE TABLE 부서 (코드 INTEGER, 이름 TEXT);
CREATE TABLE 사원 (번호 INTEGER, 부서코드 INTEGER);
INSERT INTO 부서 VALUES (10, '개발'), (20, '영업'), (30, '총무');
INSERT INTO 사원 VALUES (1, 10), (2, 10), (3, 20), (4, NULL);
SELECT COUNT(*) FROM 부서 d LEFT JOIN 사원 e ON d.코드 = e.부서코드;
```

## 해설

정답: ②

- ① 부서 수만 센 값이다. 개발 부서에 사원이 둘이다.
- ② 정답. 개발 2행 + 영업 1행 + 사원이 없는 총무 1행(사원 열 NULL) = 4행이다. 부서가 NULL 인 사원 4는 왼쪽(부서)에 짝이 없어 나오지 않는다.
- ③ 사원 4 까지 센 값인데, LEFT JOIN 은 오른쪽의 짝 없는 행을 남기지 않는다.
- ④ 짝 없는 행을 양쪽 모두 남기는 FULL JOIN 이라도 5행이다.
