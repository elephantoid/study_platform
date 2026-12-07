---
id: eip-ism-c021
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.3
reviewTarget:
  cardId: eip-ism-c022
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서버 접근통제(접근통제 요소, DAC·MAC·RBAC, 접근통제 행렬·ACL·자격 목록)는 무엇인가?

## 해설

**접근통제**는 주체(사용자·프로세스)가 객체(파일·DB·서비스)에 하는 접근을 정책에 따라 허용하거나 막는 것이다. 식별(Identification) → 인증(Authentication) → 인가(Authorization) 순으로 이뤄진다.

**정책 모델**
- **DAC(임의적)**: 신원에 따라, 소유자가 권한을 정한다.
- **MAC(강제적)**: 주체의 보안 등급과 객체의 민감도 레이블로 시스템이 강제한다.
- **RBAC(역할 기반)**: 역할(직무)에 권한을 주고 사용자에게 역할을 부여한다.

**구현 방식**
- **접근통제 행렬**: 행 = 주체, 열 = 객체, 칸 = 권한.
- **접근통제 목록(ACL)**: 행렬을 **객체 기준**으로 저장한다. 객체마다 "누가 무엇을 할 수 있는지" 목록을 둔다.
- **자격 목록(Capability List)**: 행렬을 **주체 기준**으로 저장한다. 주체마다 접근할 수 있는 객체와 권한 목록을 둔다.

서버 차원에서는 TCP Wrapper·방화벽으로 접속 IP 를 제한하고, sudo 로 관리자 권한 사용을 기록·통제한다.
