---
id: eip-ism-q021
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.2
choices:
- SQL 삽입
- 저장형 XSS
- CSRF
- 경로 조작
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

게시판 글에 악성 스크립트를 저장해 두어, 그 글을 연 다른 사용자의 브라우저에서 스크립트가 실행되게 하는 공격은?

## 해설

정답: ②

- ① DB 질의를 조작하는 공격이다.
- ② 정답. 서버에 저장된 스크립트가 열람자 브라우저에서 실행된다.
- ③ 사용자가 의도하지 않은 요청을 보내게 하는 공격이다. 스크립트 저장이 핵심이 아니다.
- ④ 파일 경로를 조작하는 공격이다.
