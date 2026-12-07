---
id: eip-ism-c010
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.1
reviewTarget:
  cardId: eip-ism-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

Secure SDLC 는 무엇이며 대표 방법론(CLASP·MS-SDL·Seven Touchpoints)은 어떻게 다른가?

## 해설

**Secure SDLC** 는 소프트웨어 개발 생명주기의 **모든 단계**(요구사항 → 설계 → 구현 → 테스트 → 유지보수)에 보안 활동을 넣는 방법이다. 결함을 늦게 발견할수록 고치는 비용이 커지므로 앞 단계부터 보안을 반영한다.

| 방법론 | 만든 곳 | 특징 |
|---|---|---|
| **CLASP** | Secure Software | 활동 중심·역할 기반 프로세스. 기존 또는 신규 개발 생명주기에 보안 활동을 통합한다. 운영 중인 시스템에 적용하기 좋다고 소개되기도 한다 |
| **MS-SDL** | 마이크로소프트 | 자사 개발 경험으로 만든 보안 강화 프로세스. 교육 → 요구 → 설계(위협 모델링) → 구현 → 검증 → 릴리스 → 대응 |
| **Seven Touchpoints** | 게리 맥그로(Cigital) | 검증된 보안 모범 사례 7가지를 SDLC 에 통합. 코드 검토·아키텍처 위험 분석·침투 시험 등 |

단계별 활동 예: 요구사항 단계의 보안 요구사항 정의, 설계 단계의 위협 모델링(STRIDE), 구현 단계의 시큐어 코딩과 정적 분석, 테스트 단계의 동적 분석·침투 시험.
