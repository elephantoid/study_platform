---
id: eip-db-q042
topicId: eip-w-db-logical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.1.3
choices:
- 카탈로그 자체도 테이블 형태로 저장되어 SQL 로 조회할 수 있다
- 뷰를 만들면 뷰의 정의가 카탈로그에 기록된다
- 질의 최적화기가 카탈로그의 통계 정보를 이용한다
- 일반 사용자가 INSERT 로 카탈로그에 행을 넣어 새 테이블을 등록한다
answerIndex: 3
reviewTarget:
  cardId: eip-db-c022
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

시스템 카탈로그에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ④

- ① 옳다.
- ② 옳다.
- ③ 옳다.
- ④ 틀리다. 사용자는 CREATE TABLE 같은 DDL 을 실행하고, 그 메타데이터는 DBMS 가 카탈로그에 등록한다.
