---
id: eip-db-q048
topicId: eip-w-db-logical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.4
choices:
- 1NF — 학생이름이 원자값이 아니다
- 2NF — 학생이름이 기본키의 일부(학번)에만 종속된다
- 3NF — 성적이 학생이름에 이행 종속된다
- BCNF — 과목코드가 결정자이다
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

수강(학번, 과목코드, 성적, 학생이름) 의 모든 값은 원자값이고, 함수 종속은 (학번, 과목코드) → 성적, 학번 → 학생이름 과 여기서 유도되는 것뿐이다. 기본키는 (학번, 과목코드)다. 이 릴레이션이 가장 먼저(가장 낮은 단계에서) 위반하는 정규형과 그 이유는?

## 해설

정답: ②

- ① 모든 값이 원자값이므로 1NF 는 만족한다.
- ② 정답. 부분 함수 종속이 있으므로 2NF 를 위반한다. (학번, 학생이름)을 별도 릴레이션으로 분해한다.
- ③ 성적은 (학번, 과목코드) 전체에 종속되므로 이유가 틀렸다. 2NF 를 위반하면 3NF·BCNF 도 만족하지 못하지만, 가장 먼저 위반하는 것은 2NF 다.
- ④ 주어진 종속에 과목코드만으로 결정되는 속성은 없다.
