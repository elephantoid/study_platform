---
id: eip-db-q031
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.3
choices:
- '1'
- '2'
- '3'
- '4'
answerIndex: 1
reviewTarget:
  cardId: eip-db-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

마지막 SELECT 가 돌려주는 COUNT(*) 값은?

```sql
CREATE TABLE A (x INTEGER);
CREATE TABLE B (x INTEGER);
INSERT INTO A VALUES (1), (2), (3), (3);
INSERT INTO B VALUES (3), (4);
SELECT COUNT(*) FROM (SELECT x FROM A EXCEPT SELECT x FROM B);
```

## 해설

정답: ②

- ① 1 만 남는 것이 아니다. 2 도 B 에 없어 남는다.
- ② 정답. EXCEPT 는 중복을 제거한 A {1, 2, 3} 에서 B 의 3 을 빼므로 {1, 2} 두 행이다.
- ③ 3 은 B 에 있어 빠진다.
- ④ EXCEPT 는 중복도 제거한다.
