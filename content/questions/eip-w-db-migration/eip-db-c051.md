---
id: eip-db-c051
topicId: eip-w-db-migration
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.2.1
reviewTarget:
  cardId: eip-db-c052
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 전환 수행 계획에는 무엇을 담는가?

## 해설

**데이터 전환 계획서**는 전환 작업을 일정·인력·위험까지 포함해 미리 정한 문서다.

- **개요와 범위**: 전환 목적, 원천·목표 시스템, 대상 데이터와 기간
- **전환 환경**: 서버·네트워크·전환 도구, 원천 데이터를 받는 방법
- **전환 방안**: 일괄 전환·단계적 전환, 전환 순서(기준 → 거래), 매핑과 정제 방법
- **조직과 역할**: 전환 담당, 업무 담당(검증), DBA
- **일정**: 준비, **모의 전환(여러 회)**, 본 전환, 안정화
- **검증 방안**: 건수·합계·표본 대조, 검증 담당과 기준
- **위험 관리와 대응**: 전환 시간 초과, 데이터 오류, **원복(fallback) 계획**과 판단 시점
- **통제 방안**: 전환 기간 중 원천 데이터 변경 동결(freeze)

모의 전환으로 소요 시간을 실측해야 허용된 서비스 중단 시간 안에 본 전환을 끝낼 수 있는지 판단할 수 있다.
