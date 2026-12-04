---
id: eip-sw-c023
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.2.2
- 1.4.3.1
reviewTarget:
  cardId: eip-sw-c024
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 시스템(송신·수신·중계)은 어떻게 식별하며, 시스템 연계 방식(직접 연계·간접 연계)과 EAI 의 유형(Point-to-Point·Hub&Spoke·Message Bus·Hybrid), ESB 는 무엇인가?

## 해설

**인터페이스 시스템 식별**: 실제 연계 사례마다 데이터의 출발지(송신 시스템), 도착지(수신 시스템), 그 사이에서 전달·변환을 맡는 노드(중계 시스템)를 구분하고, 각 시스템의 연계 담당 기능을 적는다.

**연계 방식**
- **직접 연계**: 중간 솔루션 없이 직접 연결. DB 링크, DB 연결(API), JDBC, 화면 링크, API·Open API. 구현이 쉽고 빠르지만 결합도가 높다.
- **간접 연계**: 연계 솔루션을 거쳐 연결. EAI, ESB, 소켓, 웹 서비스. 이기종 연동·장애 대응·보안에 유리하지만 비용이 든다.

**EAI(Enterprise Application Integration)**: 기업 안의 이질적인 응용 시스템을 통합한다.

| 유형 | 구조 |
|---|---|
| **Point-to-Point** | 애플리케이션끼리 1:1 로 직접 연결. 단순하지만 연결이 많아지면 관리가 어렵다 |
| **Hub & Spoke** | 중앙 허브를 거쳐 연결. 확장·관리 쉬움, **허브 장애 시 전체 영향** |
| **Message Bus (ESB)** | 애플리케이션 사이에 미들웨어(버스)를 둔다. 확장성 높음 |
| **Hybrid** | 그룹 안은 허브&스포크, 그룹 사이는 메시지 버스 |

**ESB(Enterprise Service Bus)**: 서비스 중심(SOA)으로 애플리케이션을 느슨하게 연결하는 버스형 통합 솔루션이다. 웹 서비스·표준 프로토콜 중심이다.
