---
id: eip-sw-c028
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.3.5
reviewTarget:
  cardId: eip-sw-c001
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 구현에 쓰는 미들웨어 솔루션(DB·RPC·MOM·TP 모니터·ORB·WAS)은 무엇인가?

## 해설

**미들웨어**는 운영체제와 응용 프로그램 사이, 또는 서로 다른 시스템 사이에서 통신·데이터 교환을 쉽게 해 주는 소프트웨어다.

| 미들웨어 | 하는 일 |
|---|---|
| **DB 미들웨어** | 응용과 DB 서버를 연결(ODBC, JDBC) |
| **RPC** | 원격 프로시저를 로컬 함수처럼 호출 |
| **MOM (메시지 지향)** | 메시지를 큐에 넣어 **비동기**로 주고받는다. 송신자와 수신자가 동시에 동작하지 않아도 된다. 즉시 응답보다 이기종 시스템 간 데이터 전달에 쓰고(수험서는 "느리지만 안정적"이라고 요약한다), 실제 지연과 전달 신뢰성은 메시지 보존·재전송 설정에 따라 달라진다(Kafka, RabbitMQ, IBM MQ) |
| **TP 모니터** | 트랜잭션을 처리·감시. 항공·은행처럼 사용자 수가 많아도 빠른 응답 필요(Tuxedo, CICS) |
| **ORB** | 객체지향 미들웨어. CORBA 표준으로 분산 객체를 연결 |
| **WAS** | 동적 웹 콘텐츠를 처리하는 미들웨어(Tomcat, WebLogic, Jeus) |
| **레거시 연계** | 기존 시스템을 새 시스템과 연결 |

인터페이스 솔루션으로 EAI, ESB, 웹 서비스(SOAP·WSDL·UDDI), REST API 도 쓴다.
