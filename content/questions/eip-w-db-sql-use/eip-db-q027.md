---
id: eip-db-q027
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.1
choices:
- 필요한 열만 보여 주어 보안에 도움이 된다
- 뷰 위에 다시 뷰를 정의할 수 있다
- 일반 뷰는 정의만 저장하고 데이터를 물리적으로 따로 저장하지 않는다
- 표준 SQL 에서는 ALTER VIEW 문으로 뷰의 SELECT 정의를 바꾸는 것이 기본 방법이다
answerIndex: 3
reviewTarget:
  cardId: eip-db-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

뷰에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ④

- ① 옳다. 접근 제어 수단으로 쓴다.
- ② 옳다. 뷰를 기반으로 다른 뷰를 만들 수 있다.
- ③ 옳다. 가상 테이블이다.
- ④ 틀리다. 표준 SQL 에는 뷰 정의를 바꾸는 ALTER VIEW 가 없어 DROP 후 다시 CREATE 한다(일부 DBMS 는 확장으로 지원).
