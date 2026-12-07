---
id: eip-ism-q028
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.1
choices:
- 서명 — 송신자 공개키, 검증 — 송신자 개인키
- 서명 — 송신자 개인키, 검증 — 송신자 공개키
- 서명 — 수신자 공개키, 검증 — 수신자 개인키
- 서명 — 대칭키, 검증 — 같은 대칭키
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

전자서명에서 송신자가 서명할 때와 수신자가 검증할 때 쓰는 키가 바르게 짝지어진 것은?

## 해설

정답: ②

- ① 반대다. 개인키는 본인만 가지므로 서명에 쓴다.
- ② 정답. 본인만 가진 개인키로 서명하고 누구나 가진 공개키로 검증한다.
- ③ 수신자 공개키로 암호화하는 것은 기밀성을 위한 암호화다. 서명이 아니다.
- ④ 대칭키는 양쪽이 같은 키를 가지므로 부인 방지를 줄 수 없다.
