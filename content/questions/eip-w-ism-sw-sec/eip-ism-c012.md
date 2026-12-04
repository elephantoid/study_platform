---
id: eip-ism-c012
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.3
reviewTarget:
  cardId: eip-ism-c013
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

보안 기능 영역(인증·인가·접근제어·기밀성·권한 관리)의 보안 약점은 무엇인가?

## 해설

보안 기능을 **잘못 구현하거나 빠뜨려서** 생기는 약점이다.

- **인증**: 적절한 인증 없이 중요 기능을 허용, 반복된 인증 시도 제한 없음(무차별 대입 허용), 취약한 비밀번호 허용.
- **인가·접근제어**: 부적절한 인가(사용자 권한을 확인하지 않고 처리), 중요 자원에 대한 잘못된 권한 설정.
- **기밀성**: 취약한 암호 알고리즘 사용(DES·MD5·SHA-1), 중요 정보 평문 저장·전송, **하드코드된 비밀번호·암호키**, 충분하지 않은 키 길이, 적절하지 않은 난수 사용.
- **권한 관리**: 최소 권한 원칙 위반, 관리자 기능 노출.

용어 정리: **인증(Authentication)** = 누구인지 확인, **인가(Authorization)** = 무엇을 할 수 있는지 결정, **감사·책임추적(Accounting)** = 한 일을 기록. 세 가지를 합쳐 AAA 라고 한다.
