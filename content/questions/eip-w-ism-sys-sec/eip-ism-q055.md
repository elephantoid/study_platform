---
id: eip-ism-q055
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.3
choices:
- MAC
- DAC
- RBAC
- ABAC
answerIndex: 2
reviewTarget:
  cardId: eip-ism-c021
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '2차 재검수: Gemini 1차 지적 반영본 확인 (Gemini 주간 한도로 코디네이터 결정에 따라 Sonnet)'
  at: '2026-12-17'
---

## 문제

개별 사용자에게 권한을 직접 주는 대신 조직의 직무 단위에 권한을 묶어 두고, 사용자를 그 직무에 배정해 접근을 관리하는 접근통제 모델은?

## 해설

정답: ③

- ① MAC(강제적 접근통제)은 보안 등급과 보안 정책에 따라 접근을 통제한다.
- ② DAC(임의적 접근통제)는 객체 소유자가 다른 사용자에게 권한을 부여할 수 있다.
- ③ 정답. RBAC(역할 기반 접근통제)는 역할에 권한을 연결하고 사용자에게 역할을 부여해 접근을 관리한다.
- ④ ABAC(속성 기반 접근통제)는 사용자, 자원, 행위, 환경 등의 속성을 정책에 대입해 접근을 결정한다.
