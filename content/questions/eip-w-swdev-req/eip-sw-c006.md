---
id: eip-sw-c006
topicId: eip-w-swdev-req
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.1.2.3
reviewTarget:
  cardId: eip-sw-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

요구사항 관리 도구와 요구사항 추적 매트릭스는 무엇을 하는가?

## 해설

**요구사항 관리**는 확정된 요구사항의 **변경을 통제**하고, 요구사항이 설계·구현·테스트로 어떻게 이어졌는지 **추적**하는 활동이다.

- **요구사항 관리 도구**: 요구사항 저장·버전·상태 관리, 변경 요청과 영향 분석, 추적성 관리, 보고서 생성. 예: IBM DOORS, Jira, Redmine, Polarion.
- **요구사항 추적 매트릭스(RTM)**: 요구사항 ID 를 행으로, 설계 요소·구현 모듈·테스트 케이스를 열로 두어 서로 대응시킨 표다. 순방향 추적(요구사항 → 설계·구현·테스트)으로 **대응 산출물이 없는(반영이 누락된) 요구사항**을, 역방향 추적(산출물 → 요구사항)으로 **연결된 요구사항이 없는 산출물(근거 없는 기능)** 을 찾는다.
- **변경 관리 절차**: 변경 요청 → 영향 분석(일정·비용·다른 요구사항) → 변경 승인(변경 통제 위원회, CCB) → 반영 → 기준선 갱신.
- **요구사항 기준선(Baseline)**: 공식 검토·승인을 거쳐 확정한 요구사항 집합. 이후 변경은 공식 절차로만 한다.
