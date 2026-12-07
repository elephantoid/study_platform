---
id: eip-ism-q020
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
- 입력값을 문자열 연결로 SQL 에 붙이고 오류 메시지를 숨긴다
- 매개변수화된 질의(PreparedStatement·바인드 변수)를 사용한다
- 비밀번호를 평문으로 저장해 비교 속도를 높인다
- 로그인 버튼을 자바스크립트로만 동작하게 한다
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

로그인 입력란에 `' OR '1'='1` 을 넣어 인증을 우회하는 공격을 막는 가장 근본적인 방법은?

## 해설

정답: ②

- ① 문자열 연결이 SQL 삽입의 원인이다. 오류를 숨겨도 삽입은 막지 못한다.
- ② 정답. 입력값이 SQL 문법이 아닌 데이터로만 처리된다.
- ③ 보안을 떨어뜨리고 삽입 공격과도 무관하다.
- ④ 클라이언트 쪽 제어는 우회할 수 있다.
