---
id: eip-ism-q025
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.5
choices:
- 세션 ID 를 URL 매개변수로 전달한다
- 로그인에 성공하면 세션 ID 를 새로 발급한다
- 세션 타임아웃을 없앤다
- 세션 ID 를 사용자 이름으로 만든다
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c014
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

공격자가 미리 확보한 세션 ID 를 피해자가 로그인할 때 쓰게 만드는 세션 고정 공격의 대책으로 가장 알맞은 것은?

## 해설

정답: ②

- ① URL 의 세션 ID 는 로그·리퍼러로 노출되기 쉬워 오히려 위험하다.
- ② 정답. 로그인 전 세션 ID 를 버리므로 공격자가 아는 ID 가 무효가 된다.
- ③ 사용자가 로그아웃하지 않고 자리를 비우면 세션이 자동 만료되지 않아 탈취 위험이 커진다.
- ④ 예측 가능한 ID 라 쉽게 추측된다.
