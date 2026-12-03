---
id: eip-db-q003
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.2
choices:
- 트리거
- 이벤트(스케줄러)
- 뷰
- 인덱스
answerIndex: 1
reviewTarget:
  cardId: eip-db-c002
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

매일 새벽 2시에 30일이 지난 접속 로그를 지우는 작업을 DBMS 안에서 자동화하려 한다. 가장 알맞은 객체는?

## 해설

정답: ②

- ① 트리거는 지정한 DB 이벤트(데이터 변경 등)가 일어날 때 실행된다. 시각을 예약하는 기능이 없다.
- ② 정답. 이벤트는 정해진 시각·주기에 SQL 을 실행한다.
- ③ 뷰는 저장된 질의(가상 테이블)일 뿐 실행 일정이 없다.
- ④ 인덱스는 검색 가속 구조다.
