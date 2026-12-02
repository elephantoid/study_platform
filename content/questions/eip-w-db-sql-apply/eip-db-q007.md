---
id: eip-db-q007
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.1
choices:
- UPDATE 학생 VALUES 학년 = 3 WHERE 학번 = 10;
- DELETE 학생 SET 학번 = 10;
- INSERT INTO 학생(학번, 이름) VALUES (10, '김');
- INSERT INTO 학생 WHERE 학번 = 10;
answerIndex: 2
reviewTarget:
  cardId: eip-db-c005
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 SQL 문 중 표준 SQL 문법에 맞는 것은?

## 해설

정답: ③

- ① UPDATE 는 `SET` 을 쓴다.
- ② DELETE 는 `DELETE FROM 테이블 WHERE …` 이고 `SET` 이 없다.
- ③ 정답. `INSERT INTO 테이블(열) VALUES (값)` 형식이다.
- ④ 넣을 값을 지정하지 않았다. 조건으로 골라 넣으려면 `INSERT INTO 학생(…) SELECT … FROM … WHERE …` 처럼 SELECT 쪽에 WHERE 를 둔다.
