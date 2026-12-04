---
id: eip-sw-c059
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.1.1
reviewTarget:
  cardId: eip-sw-c060
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 기능 확인은 무엇을 하며, 인터페이스 구현 기술(JSON·XML·AJAX·REST)은 무엇인가?

## 해설

**인터페이스 기능 확인**은 구현에 앞서 인터페이스 설계서(목록·명세서)에서 내·외부 모듈의 기능과 공통 기능, 데이터 인터페이스를 확인하고, 업무 시나리오에 비추어 **실제 연계에 필요한 인터페이스 기능을 식별**하는 일이다. 송수신 시스템, 연계 방식, 데이터 항목, 오류 처리, 보안 요구를 함께 본다.

**인터페이스 구현 기술**
- **JSON**: 언어 독립적인 경량 텍스트 데이터 교환 형식. 객체는 이름-값 쌍으로 표현하고, 배열·문자열·숫자·불리언·null 도 값이 된다. 자바스크립트 문법에서 왔다.
- **XML**: 태그로 구조를 기술하는 마크업 언어. 확장성이 높고 스키마(XSD)로 검증할 수 있다.
- **AJAX**: 웹 페이지 전체를 새로 고치지 않고 **비동기로** 서버와 데이터를 주고받아 일부만 갱신하는 기술(XMLHttpRequest, fetch).
- **REST**: 자원의 표현을 주고받으며 무상태 통신·균일한 인터페이스 등의 제약을 따르는 아키텍처 스타일. 웹에서는 보통 URI 로 자원을 식별하고 HTTP 메서드로 요청한다.
- **SOAP**: XML 기반의 메시지 교환 프로토콜. 서비스 설명에 WSDL, 등록·검색에 UDDI 를 함께 쓸 수 있다.

구현 방법: 데이터 통신(JSON·XML 메시지 교환) 방식과, 인터페이스 엔티티(송수신 테이블) 방식이 있다.
