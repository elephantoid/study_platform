---
id: eip-sw-c053
topicId: eip-w-swdev-test
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.2.1
reviewTarget:
  cardId: eip-sw-c054
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

결함 관리 도구와 결함 관리 프로세스, 결함 상태 흐름은 무엇인가?

## 해설

**결함(Defect)** 은 수험서에서 "소프트웨어가 개발자가 설계한 것과 다르게 동작하거나 다른 결과가 나오는 것"으로 정의한다. 용어를 나누면 **오류(Error)** 는 사람의 실수, **결함(Defect/Fault)** 은 그 실수 등으로 요구사항·설계·코드에 들어간 잘못, **실패(Failure)** 는 실행 중 요구된 동작을 하지 못하는 현상이다. 실행되지 않은 분기에 든 잘못된 조건식처럼 실패가 관찰되기 전에도 결함은 존재한다.

**결함 관리 프로세스**: 결함 관리 계획 → 결함 기록 → 결함 검토 → 결함 수정 → 결함 재확인 → 결함 상태 추적·모니터링 → 최종 결함 분석 및 보고서 작성.

**결함 상태 흐름**: 결함 등록(Open) → 결함 검토(Reviewed) → 결함 할당(Assigned) → 결함 조치(Resolved, 수정 완료) → 재확인. 재확인에서 수정이 확인되면 결함 종료(Closed), 문제가 재현되면 다시 열림(Reopened). 수정을 미루기로 하면 결함 조치 보류(Deferred), 검토 결과 결함이 아닌 것으로 판명되면 결함 해제(Clarified).

**결함 분류**: 심각도(치명적·주요·보통·경미), 우선순위, 유형(기능·UI·성능·보안·데이터).

**결함 관리 도구**: Mantis, Trac, Redmine, Bugzilla, Jira. 결함 등록, 할당, 상태 추적, 통계(결함 밀도, 추세) 기능을 제공한다.
