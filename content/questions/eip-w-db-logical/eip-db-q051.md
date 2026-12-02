---
id: eip-db-q051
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
- 기본키가 하나뿐이라 2NF 를 위반한다
- 이행 함수 종속이 있어 3NF 를 위반하므로 (사번, 부서코드)와 (부서코드, 부서명)으로 분해한다
- 이미 BCNF 이다
- 사번이 결정자이므로 3NF 를 위반한다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c026
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

사원(사번, 부서코드, 부서명) 에서 기본키는 사번이고, 함수 종속은 사번 → 부서코드, 부서코드 → 부서명 과 여기서 유도되는 것뿐이다. 이 릴레이션의 정규화에 대한 설명으로 옳은 것은?

## 해설

정답: ②

- ① 주어진 종속에서 유일한 후보키는 단일 속성 사번이므로 부분 함수 종속이 없어 2NF 를 만족한다.
- ② 정답. 사번 → 부서코드 → 부서명 의 이행 종속을 분해로 없앤다.
- ③ 3NF 를 만족하지 않으므로 BCNF 도 아니다.
- ④ 사번은 기본키(후보키)이므로 결정자여도 문제가 없다.
