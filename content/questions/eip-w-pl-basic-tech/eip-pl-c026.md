---
id: eip-pl-c026
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.2.4
reviewTarget:
  cardId: eip-pl-c027
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

TCP 와 UDP 는 어떻게 다르며, TCP 의 연결 설정과 흐름·혼잡 제어는 어떻게 하는가?

## 해설

| 구분 | TCP | UDP |
|---|---|---|
| 연결 | **연결 지향**(3-way handshake) | 비연결 |
| 신뢰성 | 순서 보장, 재전송, 오류 제어 | 보장하지 않음 |
| 흐름·혼잡 제어 | 있음 | 없음 |
| 헤더 | 20바이트 이상 | **8바이트** |
| 처리 부담 | 연결 설정·ACK·재전송 처리가 있다 | 적다 |
| 용도 | HTTP, FTP, SMTP, SSH | DNS 질의, 스트리밍, 음성 통화, DHCP, SNMP |

- **3-way handshake**: SYN → SYN+ACK → ACK. 일반적인 정상 종료는 FIN → ACK → FIN → ACK(4-way handshake).
- **흐름 제어**: 수신 측이 알린 수신 윈도우만큼 보내는 **슬라이딩 윈도우** 방식이다. (정지-대기, Go-Back-N, 선택적 재전송은 데이터 링크 등에서 쓰는 일반 흐름·오류 제어 기법이다.)
- **혼잡 제어**: 네트워크가 막히지 않게 송신량을 조절한다. **느린 시작(Slow Start)**(지수 증가) → 혼잡 회피(선형 증가), 손실 시 줄인다.
- **오류 제어**: 확인 응답(ACK), 재전송 타이머, SACK 옵션으로 누락 구간 선택적 재전송.
- 대표 포트: 20/21 FTP, 22 SSH, 23 Telnet, 25 SMTP, 53 DNS, 80 HTTP, 443 HTTPS.
