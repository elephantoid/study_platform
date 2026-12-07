---
id: eip-ism-c019
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.1
reviewTarget:
  cardId: eip-ism-c020
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서비스 공격 유형(DoS·DDoS, 스머프, SYN 플러딩, 랜드, 티어드롭, 죽음의 핑)은 무엇인가?

## 해설

**DoS(서비스 거부)** 는 인가된 사용자의 서비스 이용을 막거나 지연시키는 공격이다. 자원 고갈과 처리 결함 악용이 대표 방식이다. **DDoS** 는 여러 대(좀비 PC·봇넷)가 동시에 공격한다.

| 공격 | 방법 |
|---|---|
| **SYN 플러딩** | TCP 3-way handshake 의 SYN 만 대량으로 보내고 응답(ACK)을 하지 않아 서버의 연결 대기열을 채운다 |
| **스머프(Smurf)** | 출발지를 피해자 IP 로 위조한 ICMP Echo 요청을 **브로드캐스트 주소**로 보내, 응답이 피해자에게 몰리게 한다 |
| **죽음의 핑(Ping of Death)** | ICMP Echo 요청 조각을 재조립했을 때 IPv4 최대 길이(65,535바이트)를 넘게 만들어 취약한 시스템을 멈추게 한다 |
| **랜드(Land)** | 출발지와 목적지의 IP·포트를 **같게** 위조한 TCP 연결 요청(SYN)으로, 취약한 시스템이 자기 자신에게 응답하다 멈추게 한다 |
| **티어드롭(Teardrop)** | IP 조각의 오프셋(Fragment Offset)을 겹치게 조작해 재조립을 실패하게 한다 |
| **UDP·HTTP 플러딩** | 대량 요청으로 대역폭·서버 자원을 고갈시킨다 |

DDoS 도구: Trinoo, TFN, Stacheldraht. 대응: 패킷 필터링, SYN 쿠키, 대역폭 확보·우회(CDN·스크러빙 센터), 브로드캐스트 응답 차단.
