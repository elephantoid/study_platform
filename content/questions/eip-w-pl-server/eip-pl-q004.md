---
id: eip-pl-q004
topicId: eip-w-pl-server
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.2.1
choices:
- 브라우저의 자바스크립트에서 검증했다면 서버에서는 다시 검증하지 않아도 된다
- 클라이언트 검증은 우회할 수 있으므로 서버에서 반드시 다시 검증한다
- 숨김(hidden) 필드 값은 사용자가 바꿀 수 없으므로 신뢰해도 된다
- 쿠키 값은 서버가 발급했으므로 검증할 필요가 없다
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c003
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서버 프로그램의 입력 검증에 대한 설명으로 가장 옳은 것은?

## 해설

정답: ②

- ① 요청은 도구로 직접 만들어 보낼 수 있어 클라이언트 검증을 우회할 수 있다.
- ② 정답.
- ③ 숨김 필드도 사용자가 요청을 조작해 바꿀 수 있다.
- ④ 쿠키도 클라이언트가 조작할 수 있다.
