---
id: eip-db-q049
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
- 2NF
- BCNF
- 4NF
- 5NF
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

3NF 를 만족하는 릴레이션에서 "모든 결정자가 후보키(엄밀히는 슈퍼키)여야 한다"는 조건을 더한 정규형은?

## 해설

정답: ②

- ① 부분 함수 종속을 없앤 단계다.
- ② 정답. BCNF 는 모든 결정자가 후보키여야 한다.
- ③ 다치 종속을 없앤 단계다.
- ④ 조인 종속을 없앤 단계다.
