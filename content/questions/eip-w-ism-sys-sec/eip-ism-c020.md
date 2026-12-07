---
id: eip-ism-c020
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.2
reviewTarget:
  cardId: eip-ism-c021
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서버 인증 방식(지식·소유·생체 기반, 다중 인증, SSO, 인증 프로토콜)은 무엇인가?

## 해설

**인증 유형**

| 유형 | 근거 | 예 |
|---|---|---|
| **지식 기반** (Something you know) | 알고 있는 것 | 비밀번호, PIN |
| **소유 기반** (Something you have) | 가지고 있는 것 | OTP 토큰, 스마트카드, 인증서의 개인키 |
| **생체 기반** (Something you are) | 신체 특징 | 지문, 홍채, 얼굴 |
| 행위 기반 (Something you do) | 행동 특징 | 서명, 음성, 키 입력 패턴 |
| 위치 기반 (Somewhere you are) | 위치 | GPS, 접속 IP |

- 기본 3요소는 지식·소유·생체다. 행위 기반은 행동 생체정보로 보기도 하고, 위치·IP 는 추가 인증이 필요한지 판단하는 신호로 많이 쓴다.
- **다중 요소 인증(MFA)**: 서로 다른 **유형** 둘 이상을 함께 쓴다. 비밀번호 + OTP 는 2요소, 비밀번호 + 보안 질문은 둘 다 지식 기반이라 2요소가 아니다.
- **SSO(Single Sign-On)**: 한 번 인증하면 여러 시스템을 다시 로그인하지 않고 쓴다. 예: SAML, OpenID Connect.
- **커버로스(Kerberos)**: 대칭키와 티켓 기반의 인증 프로토콜. KDC(인증 서버 + 티켓 발급 서버)가 티켓을 발급한다.
- **OAuth**: 비밀번호를 넘기지 않고 제3자 앱에 자원 접근 권한(토큰)을 위임하는 **인가** 프레임워크다.
