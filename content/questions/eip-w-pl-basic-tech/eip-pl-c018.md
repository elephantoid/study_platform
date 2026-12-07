---
id: eip-pl-c018
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.1
reviewTarget:
  cardId: eip-pl-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

운영체제의 목적·성능 기준과 종류(윈도우·유닉스·리눅스·모바일)는 무엇인가?

## 해설

**운영체제**는 하드웨어를 관리하고 사용자와 응용 프로그램에 편리한 인터페이스를 제공하는 시스템 소프트웨어다.

- **성능 평가 기준**: **처리 능력**(Throughput, 단위 시간당 처리량, 클수록 좋다), **반환 시간**(Turnaround Time, 작업 제출부터 결과까지, 짧을수록 좋다), **신뢰도**(Reliability, 정해진 조건·기간 동안 고장 없이 기능을 수행하는 정도), **사용 가능도**(Availability, 필요할 때 쓸 수 있는 정도).
- **대표 운영 방식**: 일괄 처리, 다중 프로그래밍, 시분할, 다중 처리, 실시간 처리, 분산 처리.

| 운영체제 | 특징 |
|---|---|
| Windows | GUI, 선점형 멀티태스킹, 플러그 앤 플레이. 데스크톱판은 개인용, 서버판은 서버 운영용 |
| UNIX | 대부분 C 로 작성되어 이식성이 높다. 다중 사용자·다중 작업. 계층적 파일 시스템. 구성: 커널·셸·유틸리티 |
| Linux | 유닉스 계열의 오픈소스 커널(리누스 토르발스) |
| Android / iOS | 모바일 운영체제. 안드로이드는 리눅스 커널 기반 |

- **커널**: 프로세스·메모리·입출력·파일 관리를 맡는 핵심. 부팅 시 메모리에 상주한다.
- **셸**: 사용자 명령을 해석해 커널에 전달하는 **명령어 해석기**(sh, bash, csh, ksh).
