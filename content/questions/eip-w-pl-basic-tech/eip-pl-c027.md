---
id: eip-pl-c027
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.3.1
reviewTarget:
  cardId: eip-pl-c028
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

웹 서버와 WAS 는 어떻게 다르며 각각 무엇을 처리하는가?

## 해설

| 구분 | 웹 서버 | WAS (웹 애플리케이션 서버) |
|---|---|---|
| 주된 처리 대상 | **정적 콘텐츠**(HTML, 이미지, CSS, JS 파일) | **동적 콘텐츠**(요청마다 업무 로직으로 결과를 만들고 필요하면 DB 에 접근한다. 정적 파일도 제공할 수 있다) |
| 예 | Apache HTTP Server, Nginx, IIS | Tomcat, JBoss(WildFly), WebLogic, WebSphere, Jeus |
| 역할 | HTTP 요청 수신, 정적 파일 응답, 동적 요청을 WAS 로 전달, 리버스 프록시, 로드 밸런싱, SSL 처리 | 서블릿·JSP 실행, 트랜잭션·DB 연결 관리(커넥션 풀) |

- **일반 구성**: 클라이언트 → 웹 서버 → WAS → DB 서버. 웹 서버가 정적 요청을 바로 처리해 WAS 부하를 줄이고, WAS 를 외부에서 숨겨 보안을 높인다.
- **웹 서버의 기능**: HTTP 처리, 통신 기록(로그), 정적 파일 관리, 대역폭 제한, 가상 호스팅(한 서버에 여러 도메인), 인증.
- **미들웨어**: 서로 다른 시스템 사이를 이어 주는 소프트웨어. WAS 외에 메시지 지향 미들웨어(MOM), TP 모니터, ORB, RPC 가 있다.
