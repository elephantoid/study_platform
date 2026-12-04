---
id: eip-ism-c025
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.2.2
reviewTarget:
  cardId: eip-ism-c026
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

보안 솔루션(방화벽·IDS·IPS·WAF·VPN·NAC·DLP·SIEM·ESM)은 각각 무엇을 하는가?

## 해설

| 솔루션 | 하는 일 |
|---|---|
| **방화벽** | 정책(IP·포트·프로토콜)에 따라 들어오고 나가는 트래픽을 허용·차단한다 |
| **IDS** (침입 탐지) | 침입을 **탐지하고 알린다**(차단은 하지 않음). 오용 탐지(시그니처)·이상 탐지(정상 패턴과의 차이) |
| **IPS** (침입 방지) | 침입을 탐지하면 **실시간으로 차단**한다 |
| **WAF** (웹 방화벽) | HTTP 내용을 분석해 SQL 삽입·XSS 같은 웹 공격을 막는다 |
| **VPN** | 공유 네트워크 위에 논리적으로 분리된 사설 통신로를 만든다. 인터넷 VPN 은 IPsec·SSL/TLS 로 암호화한다 |
| **NAC** (네트워크 접근 제어) | 내부망에 붙는 단말의 보안 상태(백신·패치)를 확인해 접속을 허용·격리한다 |
| **DLP** (데이터 유출 방지) | 중요 정보가 메일·USB·업로드 등으로 나가는 것을 탐지·차단한다 |
| **SIEM / ESM** | 여러 보안 장비·시스템의 로그를 모아 **상관 분석**하고 위협을 탐지한다 |
| **허니팟** | 일부러 취약하게 만든 미끼 시스템으로 공격자를 유인해 행동을 관찰한다 |

오용 탐지는 알려진 공격에 정확하지만 새로운 공격을 놓치고, 이상 탐지는 새로운 공격을 잡을 수 있지만 오탐이 많다.
