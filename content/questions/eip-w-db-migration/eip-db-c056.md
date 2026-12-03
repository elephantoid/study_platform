---
id: eip-db-c056
topicId: eip-w-db-migration
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.3.3
reviewTarget:
  cardId: eip-db-c048
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

오류 데이터 측정은 어떻게 하며, 측정 결과를 어떻게 관리하는가?

## 해설

**오류 데이터 측정**은 정해진 품질 규칙으로 오류 건수와 비율을 세어, 정제가 필요한 규모와 우선순위를 정하는 일이다.

- **측정 방법**: 품질 규칙(필수 값, 형식, 범위, 참조, 중복)마다 위반 건수를 세고, **오류율 = 오류 건수 ÷ 전체 건수** 로 나타낸다. 전수 측정이 어려우면 표본을 뽑는다.
- **오류 분류**: 원인(입력 실수, 시스템 결함, 규칙 변경), 심각도(전환 불가, 업무 영향, 경미), 처리 주체(전환팀 자동 보정, 업무 담당 수작업)로 나눈다.
- **오류 목록 관리**: 오류 ID, 대상 테이블·열, 오류 내용, 심각도, 조치 방법, 담당자, 상태(발견 → 조치 중 → 완료 → 검증)를 기록한다.
- 모의 전환을 반복하며 오류율이 줄어드는지 추적하고, 목표 오류율에 도달해야 본 전환에 들어간다.
