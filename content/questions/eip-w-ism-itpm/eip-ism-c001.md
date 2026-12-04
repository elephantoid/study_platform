---
id: eip-ism-c001
topicId: eip-w-ism-itpm
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.1.1
reviewTarget:
  cardId: eip-ism-c002
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

네트워크 신기술 용어(SDN·NFV·메시 네트워크·IoT·5G 슬라이싱)는 각각 무엇인가?

## 해설

| 용어 | 뜻 |
|---|---|
| **SDN** (Software Defined Networking) | 네트워크 장비의 **제어부(control plane)와 전달부(data plane)를 분리**하고, 중앙 컨트롤러가 소프트웨어로 경로·정책을 제어한다. OpenFlow 가 대표 프로토콜이다 |
| **NFV** (Network Functions Virtualization) | 방화벽·라우터·로드밸런서 같은 네트워크 기능을 전용 하드웨어 대신 **범용 서버의 가상 머신·소프트웨어**로 구현한다 |
| **메시 네트워크** (Mesh Network) | 노드들이 그물처럼 서로 연결되어 데이터를 중계한다. 한 경로가 끊겨도 다른 경로로 우회한다. 무선 메시는 재난·대규모 IoT 환경에 쓴다 |
| **IoT** (Internet of Things) | 사물에 센서·통신 기능을 넣어 인터넷으로 정보를 주고받는다 |
| **네트워크 슬라이싱** | 하나의 5G 물리망을 용도별(초저지연·대용량 등) 독립 **가상 네트워크**로 나눠 쓴다 |

SDN 은 "제어를 소프트웨어로 중앙화", NFV 는 "장비 기능을 소프트웨어로 가상화"다. 둘은 함께 쓰이지만 같은 개념이 아니다.
