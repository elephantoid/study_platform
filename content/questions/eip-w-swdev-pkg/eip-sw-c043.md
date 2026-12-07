---
id: eip-sw-c043
topicId: eip-w-swdev-pkg
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.7.1.3
reviewTarget:
  cardId: eip-sw-c044
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

애플리케이션 모니터링·분석 도구는 교재에서 어떻게 분류하며, 그중 성능 관리 도구(APM)는 어떤 지표를 수집하는가?

## 해설

**애플리케이션 모니터링**은 배포된 애플리케이션의 **성능·변경·동작 상태**를 계속 관찰해 문제를 빨리 찾고 고치는 일이다.

**APM(Application Performance Management/Monitoring)**: 응답 시간, 처리량(TPS), 오류율, 자원 사용량(CPU·메모리), 트랜잭션 추적을 수집·분석한다. 예: Jennifer, Scouter, Pinpoint, New Relic, Datadog.

**모니터링 도구 분류(교재)**
- **변경 관리**: 애플리케이션 사이의 종속 관계를 분석·모니터링(ChangeMiner).
- **성능 관리**: 트랜잭션 수, 처리 시간, 응답 시간, 자원 사용량 분석(Jennifer, Scouter).
- **정적 분석**: 코딩 규칙·결함 분석(PMD, Cppcheck, SonarQube, Checkstyle).
- **동적 분석**: 실행 중 메모리 누수·스레드 결함 분석(Avalanche, Valgrind).

운영 지표 외에 로그 수집·분석(ELK 스택), 알림(임계값 초과 시)을 함께 구성한다.
