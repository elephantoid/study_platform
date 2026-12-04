---
id: eip-ism-q029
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
- 버퍼 오버플로 — 길이를 제한하는 함수 사용과 경계 검사
- 정수 오버플로 — 세션 ID 재발급
- 널 포인터 역참조 — HTML 이스케이프
- 경로 조작 — 스택 가드
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

할당된 메모리보다 많은 데이터를 써서 인접 메모리의 반환 주소 등을 덮어쓰게 하는 약점과 그 대책이 바르게 짝지어진 것은?

## 해설

정답: ①

- ① 정답.
- ② 정수 오버플로는 정수 값 범위를 넘는 문제이고, 세션 ID 재발급은 세션 고정 대책이다.
- ③ 널 포인터 역참조의 대책은 널 검사다. HTML 이스케이프는 XSS 대책이다.
- ④ 경로 조작의 대책은 경로 검증이다. 스택 가드는 버퍼 오버플로 대책이다.
