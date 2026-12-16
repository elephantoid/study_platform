---
id: eip-pl-q069
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.5
choices:
- '"$@"'
- '"$*"'
- '"$$"'
- '"$#"'
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c022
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

Bourne 계열 셸 스크립트에서 전달된 위치 매개변수 전체를 각각 별도의 인자로 확장하는 표기는?

## 해설

정답: ①

- ① 정답. `"$@"`는 따옴표 안에서도 각 위치 매개변수를 개별 인자로 유지한다.
- ② `"$*"`는 따옴표 안에서 위치 매개변수 전체를 하나의 문자열로 취급한다.
- ③ `$$`는 현재 셸의 프로세스 ID를 나타낸다.
- ④ `$#`는 위치 매개변수의 개수를 나타낸다.
