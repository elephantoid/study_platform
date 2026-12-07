---
id: eip-db-q067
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
- 참조 무결성
- 도메인 무결성
- 키 무결성
answerIndex: 1
reviewTarget:
  cardId: eip-db-c039
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

사원 테이블의 부서코드는 부서 테이블의 기본키를 참조하는 외래키다. 부서코드의 허용 범위 안에 있는 값 '99'를 넣었으나, 부서 테이블에 그 값이 없어 거부되었다. 어떤 무결성 때문인가?

## 해설

정답: ②

- ① 기본키의 NULL·중복을 막는 규칙이다.
- ② 정답. 외래키는 참조하는 테이블에 실제로 있는 값이거나 NULL 이어야 한다.
- ③ 값의 타입과 범위에 관한 규칙이다.
- ④ 각 릴레이션에 키가 하나 이상 있어야 한다는 규칙이다.
