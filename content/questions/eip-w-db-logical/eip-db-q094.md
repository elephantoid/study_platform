---
id: eip-db-q094
topicId: eip-w-db-logical
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.4
choices:
- 1NF
- 2NF
- 3NF
- BCNF
answerIndex: 2
reviewTarget:
  cardId: eip-db-c026
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-17'
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  reasons:
  - CC 가 다시 쓴 카드의 다른 계열 검수 (codex exec 직접 호출, effort medium)
  at: '2026-12-17'
---

## 문제

릴레이션 수강지도(학생, 과목, 교수)에서 함수 종속은 (학생, 과목) → 교수, 교수 → 과목 과 여기서 유도되는 것뿐이다(교수 한 명은 한 과목만 맡는다). 후보키는 (학생, 과목)과 (학생, 교수)다. 이 릴레이션이 만족하는 가장 높은 정규형은?

## 해설

정답: ③

- ① 모든 값이 원자값이면 만족한다. 더 높은 정규형도 만족하므로 가장 높은 것이 아니다.
- ② 부분 함수 종속은 비주요 속성이 후보키 일부에 종속될 때 문제가 된다. 세 속성 모두 어떤 후보키에 속하는 주요 속성이라 비주요 속성이 없으므로 2NF를 만족한다.
- ③ 정답. 비주요 속성이 없으므로 이행 종속으로 3NF를 어길 수도 없다. 따라서 3NF까지 만족한다.
- ④ 교수 → 과목 에서 결정자 교수는 후보키(슈퍼키)가 아니므로 BCNF를 만족하지 않는다. 교수(교수, 과목)과 수강(학생, 교수)로 나누면 BCNF가 된다.
