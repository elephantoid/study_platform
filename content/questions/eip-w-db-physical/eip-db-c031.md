---
id: eip-db-c031
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.3
reviewTarget:
  cardId: eip-db-c032
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터베이스 이중화(다중화) 구성은 어떤 방식이 있으며 무엇이 다른가?

## 해설

**DB 이중화**는 장애가 나도 서비스를 이어 가고(가용성), 데이터를 잃지 않도록(지속성) DB 서버나 데이터를 여러 벌 두는 것이다.

- **Active-Standby (Hot/Warm/Cold)**: 한 대만 서비스하고 대기 서버가 장애 때 넘겨받는다(페일오버). Hot 은 대기 서버가 계속 동기화되어 즉시 전환되고, Cold 는 장애 뒤에 기동·복구한다.
- **Active-Active**: 여러 대가 동시에 서비스한다. 부하를 나누지만 동시 갱신 충돌(동기화) 관리가 어렵다. 예: 오라클 RAC 는 여러 인스턴스가 하나의 공유 디스크를 함께 쓰는 클러스터다(데이터 사본을 두는 방식이 아니다).
- **복제 방식**: **동기** 복제는 대기 쪽이 변경(로그)을 받아 저장했다는 확인을 받은 뒤 커밋 완료를 응답한다(주 DB 만의 장애에서는 손실 없음, 지연 증가). **비동기** 복제는 먼저 커밋하고 나중에 보낸다(빠름, 장애 시 일부 손실 가능).
- **구현 수단**: 로그 전송(Log Shipping), 스토리지 복제, DBMS 복제(Replication, 주-종).
- 관련 지표: **RPO**(장애 시 잃어도 되는 데이터의 최대 시간 범위, 예: 최근 5분), **RTO**(장애부터 서비스 복구까지 허용 시간).
