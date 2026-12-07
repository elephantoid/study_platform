---
id: eip-pl-c024
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.2.2
reviewTarget:
  cardId: eip-pl-c025
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

OSI 7계층의 계층별 기능·데이터 단위·대표 프로토콜과 장비는 무엇인가?

## 해설

| 계층 | 기능 | 데이터 단위 | 프로토콜·장비 |
|---|---|---|---|
| 7 응용 | 사용자 서비스 | 메시지 | HTTP, FTP, SMTP, DNS, Telnet |
| 6 표현 | 형식 변환, 암호화, 압축 | 데이터 | JPEG, MPEG, SSL(교재에 따라) |
| 5 세션 | 대화 관리, 동기점 | 데이터 | (RPC, NetBIOS 등을 예로 든다) |
| 4 전송 | 종단 간 전송(TCP 는 신뢰성·흐름·오류 제어) | **세그먼트**(UDP 는 데이터그램) | TCP, UDP |
| 3 네트워크 | 경로 설정(라우팅), 논리 주소 | **패킷** | IP, ICMP, 라우터 (ARP 는 교재에 따라 여기에 둔다) |
| 2 데이터링크 | 인접 노드 간 오류·흐름 제어, MAC 주소 | **프레임** | Ethernet, HDLC, PPP, 브리지·스위치 |
| 1 물리 | 비트 전송, 전기·기계적 특성 | **비트** | RS-232C, 허브·리피터 |

- 외우는 순서(아래부터): **물·데·네·전·세·표·응**.
- **TCP/IP 4계층**: 네트워크 접근(1·2) → 인터넷(3) → 전송(4) → 응용(5·6·7).
- 송신 측은 위에서 아래로 헤더를 붙이고(캡슐화), 수신 측은 아래에서 위로 떼어 낸다.
