---
id: eip-db-c002
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.2
reviewTarget:
  cardId: eip-db-c003
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DBMS 의 이벤트(event, 스케줄러)는 무엇이고 트리거와 어떻게 다른가?

## 해설

**이벤트**는 DBMS 안의 스케줄러가 **정해진 시각이나 주기**에 SQL 을 자동 실행하는 객체다. 예를 들어 MySQL 의 `CREATE EVENT … ON SCHEDULE EVERY 1 DAY DO …` 가 있다. 매일 밤 오래된 로그를 지우거나 집계 테이블을 갱신하는 배치 작업에 쓴다.

| 구분 | 트리거 | 이벤트 |
|---|---|---|
| 실행 계기 | 데이터 변경(INSERT·UPDATE·DELETE) | 시간(일회 또는 주기) |
| 대상 | 특정 테이블 | 테이블과 무관 |
| 트랜잭션 | 호출한 문장의 트랜잭션에 속한다 | 자기 실행 단위로 돈다 |

이벤트는 OS 의 cron 대신 DB 안에서 일정을 관리하는 방법이다. 스케줄러가 켜져 있어야 동작한다(MySQL 은 `event_scheduler=ON`).
