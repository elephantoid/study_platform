---
id: eip-pl-q006
topicId: eip-w-pl-server
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.2.2
choices:
- '200'
- '401'
- '403'
- '500'
answerIndex: 2
reviewTarget:
  cardId: eip-pl-c004
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인증은 되었지만 해당 자원에 접근할 권한이 없을 때 서버가 돌려주는 HTTP 상태 코드는?

## 해설

정답: ③

- ① 성공이다.
- ② 인증이 필요하거나 인증에 실패했을 때다.
- ③ 정답. 권한이 없어 거부(Forbidden)한다.
- ④ 서버 내부 오류다.
