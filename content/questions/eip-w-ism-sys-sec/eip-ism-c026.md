---
id: eip-ism-c026
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.2.3
reviewTarget:
  cardId: eip-ism-c010
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

취약점 분석은 어떤 절차로 하며, 취약점 진단 방법(정적·동적 분석, 모의해킹)은 무엇인가?

## 해설

**취약점 분석**은 시스템·네트워크·응용의 보안 약점을 찾아 위험도를 평가하고 대책을 세우는 일이다.

**절차**: 대상 선정·자산 식별 → 진단 기준 수립 → 취약점 진단(점검 도구·수동 점검) → 결과 분석·위험도 평가 → 보완 계획·조치 → 이행 확인.

**진단 방법**
- **정적 분석(SAST)**: 실행하지 않고 소스 코드를 분석해 보안 약점을 찾는다. 개발 단계에서 쓴다.
- **동적 분석(DAST)**: 실행 중인 애플리케이션에 요청을 보내 취약점을 찾는다.
- **모의해킹(침투 테스트)**: 실제 공격자처럼 공격을 시도해 뚫리는지 확인한다.
- **설정 점검**: 운영체제·DBMS·웹 서버의 보안 설정(불필요한 서비스, 기본 계정, 권한)을 기준표로 점검한다.

**위험도 평가**: CVSS 로 심각도를 점수화하고, 자산 가치와 함께 조치 우선순위를 정한다.
