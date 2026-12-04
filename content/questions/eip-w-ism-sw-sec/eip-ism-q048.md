---
id: eip-ism-q048
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.2
choices:
- 부적절한 자원 해제 — finally 블록이나 try-with-resources 로 반드시 해제한다
- 세션 고정 — 로그인 시 세션 ID 를 재발급한다
- SQL 삽입 — 바인드 변수를 쓴다
- 경로 조작 — 경로를 정규화한다
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

예외가 발생한 경로에서 DB 연결과 파일 핸들을 닫지 않아 시간이 지나며 자원이 고갈되는 보안 약점과 그 대책이 바르게 짝지어진 것은?

## 해설

정답: ①

- ① 정답. 코드 오류 영역의 약점이다. 예외 경로에서도 해제되도록 finally·try-with-resources·with 를 쓴다.
- ② 설계 단계의 세션 통제에서 다루는 세션 고정 방지 대책이다.
- ③ 입력데이터 검증 및 표현 영역의 약점과 대책이다.
- ④ 입력데이터 검증 및 표현 영역의 약점과 대책이다.
