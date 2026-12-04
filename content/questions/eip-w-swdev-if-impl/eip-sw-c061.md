---
id: eip-sw-c061
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.2.1
reviewTarget:
  cardId: eip-sw-c062
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 보안 위협과 대책(네트워크·애플리케이션·DB 영역)은 무엇인가?

## 해설

인터페이스는 시스템 경계를 넘나들어 **도청, 변조, 위조, 재전송** 같은 공격을 받기 쉽다.

| 영역 | 위협 | 대책 |
|---|---|---|
| **네트워크** | 스니핑(도청), 스푸핑, 변조 | 전송 데이터 보호: **IPsec**(네트워크 계층), **TLS**(SSL 후속, 전송 계층), **S-HTTP**(응용 계층) |
| **애플리케이션** | 입력값 조작, 인증 우회 | 시큐어 코딩(입력 검증), 인증·인가, 세션 관리, 메시지 서명 |
| **데이터베이스** | 중요 데이터 노출, 불법 접근 | 데이터 암호화(컬럼·TDE), 접근 권한 최소화, 감사 로그 |

- **IPsec**: IP 계층 보안 프로토콜 모음. AH 는 데이터 출처 인증과 무결성, ESP 는 설정에 따라 기밀성(암호화)과 출처 인증·무결성을 제공한다. AH·ESP 는 각각 또는 함께 쓴다. 전송 모드·터널 모드.
- **TLS**(SSL 의 후속): HTTPS 의 기반. 서버 인증과 전송 데이터의 기밀성·무결성을 제공하고, 필요하면 클라이언트도 인증한다.
- **S-HTTP**: HTTP 메시지 단위로 암호화하는 응용 계층 프로토콜(지금은 거의 쓰지 않는다).
- 그 밖에: 송수신 시스템 IP 허용 목록, 전문 전자서명, 재전송 방지(타임스탬프·일련번호), 키 관리.
