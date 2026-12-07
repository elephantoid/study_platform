---
id: eip-pl-q051
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.2.3
choices:
- '32'
- '30'
- '62'
- '14'
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c025
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

192.168.10.0/27 네트워크에서 한 서브넷에 할당할 수 있는 호스트(장비) 주소의 개수는?

## 해설

정답: ②

- ① 서브넷의 전체 주소 수다. 네트워크 주소와 브로드캐스트 주소를 빼야 한다.
- ② 정답. 2^(32−27) − 2 = 32 − 2 = 30 이다.
- ③ /26 의 호스트 수다.
- ④ /28 의 호스트 수다.
