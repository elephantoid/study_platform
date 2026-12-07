---
id: eip-ism-c018
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.4
reviewTarget:
  cardId: eip-ism-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

API 오용 영역의 보안 약점(DNS lookup 에 의존한 보안 결정, 취약한 API 사용)은 무엇인가?

## 해설

**API 오용**은 보안에 취약한 API 를 쓰거나, API 를 의도와 다르게 써서 생기는 약점이다.

- **DNS lookup 에 의존한 보안 결정**: 도메인 이름으로 신뢰 여부를 판단하면, 공격자가 DNS 캐시를 오염시켜(DNS 스푸핑) 우회할 수 있다. 대책: 신원은 검증된 클라이언트 인증서 같은 별도 인증 수단으로 확인한다(IP 허용 목록은 보조 수단).
- **취약한 API 사용**: 경계 검사를 하지 않는 `gets()`·`strcpy()`·`sprintf()` 같은 함수, 보안상 금지된 함수. 대책: 버퍼 크기를 넘기는 `fgets()`·`snprintf()` 같은 대체 함수. `strncpy()` 는 널 종료가 보장되지 않으므로 함께 확인한다.
- 직접 `System.exit()` 를 호출해 웹 컨테이너까지 종료하는 것도 API 오용 사례로 든다.
