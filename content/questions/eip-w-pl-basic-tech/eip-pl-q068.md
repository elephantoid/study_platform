---
id: eip-pl-q068
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.2.4
choices:
- TTL 값
- ACK 번호
- 포트 주소의 체크섬
- 윈도 크기만으로 구성된 응답
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c026
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

TCP에서 수신 측이 데이터를 받았음을 송신 측에 알리는 데 주로 사용하는 제어 정보는?

## 해설

정답: ②

- ① TTL은 IP 패킷이 네트워크에서 순환하는 것을 제한하는 값이다.
- ② 정답. TCP는 ACK 번호를 이용해 수신한 데이터의 다음에 기대하는 바이트를 알린다.
- ③ TCP 세그먼트에는 체크섬이 있지만, 수신 확인을 나타내는 주 제어 정보는 ACK 번호이다.
- ④ 윈도 크기는 수신 가능한 데이터 양을 알리는 흐름 제어 정보이며 확인 응답 자체를 대신하지 않는다.
