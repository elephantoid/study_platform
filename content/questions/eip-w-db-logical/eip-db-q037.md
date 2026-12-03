---
id: eip-db-q037
topicId: eip-w-db-logical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.1.1
choices:
- 후보키이다
- 슈퍼키이지만 최소성을 만족하지 않아 후보키가 아니다
- 기본키이다
- 외래키이다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c020
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

학생(학번, 주민번호, 이름, 학과) 릴레이션에서 학번과 주민번호가 각각 학생을 유일하게 식별한다. 학생 릴레이션에는 외래키가 없다. (학번, 이름)에 대한 설명으로 옳은 것은?

## 해설

정답: ②

- ① 이름을 빼도 학번만으로 식별되므로 최소성이 없다.
- ② 정답. 유일성은 있지만 최소성이 없으므로 슈퍼키다.
- ③ 기본키는 후보키 중에서 고른다. (학번, 이름)은 후보키가 아니다.
- ④ 지문에서 학생 릴레이션에 외래키가 없다고 했다.
