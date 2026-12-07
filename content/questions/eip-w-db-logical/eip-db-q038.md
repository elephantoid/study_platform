---
id: eip-db-q038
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
- 슈퍼키가 아니다
- 대체키
- 외래키
- 복합키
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

후보키가 학번과 주민번호 둘이고 학번을 기본키로 정했다. 기본키로 뽑히지 않은 후보키인 주민번호를 무엇이라 하는가?

## 해설

정답: ②

- ① 후보키는 모두 슈퍼키다.
- ② 정답. 기본키가 되지 못한 후보키는 대체키다.
- ③ 외래키는 참조 제약에 따른 분류이고, 지문에는 참조 관계가 없다.
- ④ 한 속성으로 된 키다.
