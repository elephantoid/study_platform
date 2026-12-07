---
id: eip-ism-q035
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.1
choices:
- SYN 플러딩
- 티어드롭
- 스머프
- 랜드
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

TCP 3-way handshake 에서 SYN 패킷만 대량으로 보내고 마지막 ACK 를 보내지 않아 서버의 연결 대기열을 고갈시키는 공격은?

## 해설

정답: ①

- ① 정답. 대표 대응은 SYN 쿠키다. 대기 시간 단축·대기열 확대는 제한적인 완화책이다.
- ② IP 조각 재조립을 방해하는 공격이다.
- ③ ICMP 브로드캐스트를 이용하는 공격이다.
- ④ 출발지와 목적지를 같게 위조하는 공격이다.
