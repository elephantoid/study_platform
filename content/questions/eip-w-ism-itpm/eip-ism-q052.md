---
id: eip-ism-q052
topicId: eip-w-ism-itpm
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.1.1
choices:
- NFV
- 네트워크 슬라이싱
- 메시 네트워크
- NAT
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c001
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-17'
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  reasons:
  - CC 가 다시 쓴 카드의 다른 계열 검수 (codex exec 직접 호출, effort medium)
  at: '2026-12-17'
---

## 문제

하나의 5G 물리 네트워크를 초저지연·초대용량 같은 서비스 요구에 따라 논리적으로 분리된 여러 가상 네트워크로 나누어 제공하는 기술은?

## 해설

정답: ②

- ① 방화벽·라우터 같은 네트워크 기능을 범용 서버의 소프트웨어로 구현하는 기술이다. 망을 서비스별로 나누는 것은 아니다.
- ② 정답. 물리망 하나를 용도별 논리 망(슬라이스)으로 나누고, 슬라이스마다 서비스에 필요한 지연·용량 목표를 정해 자원을 관리한다.
- ③ 노드가 그물처럼 서로 연결되어 데이터를 중계하는 구조다. 한 경로가 끊겨도 우회할 수 있다.
- ④ 네트워크 경계에서 패킷의 IP 주소를 다른 IP 주소로 바꿔 주는 주소 변환 기술이다(사설↔공인 변환이 대표적이다).
