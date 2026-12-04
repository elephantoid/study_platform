---
id: eip-ism-q031
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.4
choices:
- DNS lookup 에 의존한 보안 결정
- 세션 고정
- 정수 오버플로
- XSS
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

접속한 클라이언트의 도메인 이름이 신뢰 목록에 있으면 인증 없이 접근을 허용하는 코드의 약점은?

## 해설

정답: ①

- ① 정답. DNS 정보는 위조될 수 있어 보안 결정의 근거로 쓰면 안 된다(API 오용 영역).
- ② 세션 ID 를 고정시키는 공격이다.
- ③ 정수 범위 초과 문제다.
- ④ 스크립트 삽입 공격이다.
