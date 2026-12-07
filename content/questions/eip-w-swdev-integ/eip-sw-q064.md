---
id: eip-sw-q064
topicId: eip-w-swdev-integ
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.6.1.1
choices:
- 공유 메모리
- 소켓
- 파이프
- 메시지 큐
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c036
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

여러 프로세스가 같은 메모리 영역을 함께 사용해 데이터를 주고받는 IPC 방식은?

## 해설

정답: ①

- ① 정답. 빠르지만 동기화(세마포어 등)가 필요하다.
- ② 통신 양 끝점으로 데이터를 주고받는다. 네트워크 통신과 같은 호스트의 프로세스 간 통신 모두에 쓴다.
- ③ 한 방향 바이트 스트림이다.
- ④ 메시지 단위로 큐에 넣고 꺼낸다.
