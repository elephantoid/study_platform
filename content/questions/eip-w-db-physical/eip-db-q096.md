---
id: eip-db-q096
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.3.1
choices:
- 개체 무결성
- 사용자 정의 무결성
- 참조 무결성
- 도메인 무결성
answerIndex: 3
reviewTarget:
  cardId: eip-db-c039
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

나이 열에 0 이상 130 이하의 값만 입력되도록 지정하는 제약 조건과 가장 관련 있는 무결성은?

## 해설

정답: ④

- ① 개체 무결성은 기본키가 NULL이거나 중복되지 않도록 한다.
- ② 사용자 정의 무결성은 업무 규칙에 따라 별도로 정의한 제약을 뜻한다.
- ③ 참조 무결성은 외래키 값이 참조 대상과 일치하도록 한다.
- ④ 정답. 도메인 무결성은 속성이 허용된 자료형과 값의 범위 또는 형식을 따르도록 한다.
