---
id: eip-sw-q047
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.3.5
choices:
- RPC
- MOM
- TP 모니터
- ORB
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c028
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

메시지를 큐에 넣어 비동기로 주고받아, 송수신 시스템이 동시에 동작하지 않아도 안정적으로 데이터를 전달하는 미들웨어는?

## 해설

정답: ②

- ① 원격 함수를 동기적으로 호출하는 방식이 기본이다.
- ② 정답. 메시지 지향 미들웨어다.
- ③ 트랜잭션을 처리·감시하는 미들웨어다.
- ④ 분산 객체를 연결하는 객체 미들웨어다.
