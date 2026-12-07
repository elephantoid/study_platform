---
id: eip-db-q078
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.5.4
choices:
- 실행 계획을 확인해 불필요한 전체 테이블 스캔을 찾는다
- 인덱스 칼럼을 함수로 가공한 조건을 가공하지 않는 조건으로 바꾼다
- 필요 없는 칼럼까지 모두 가져오도록 SELECT * 를 쓴다
- 반복 실행되는 SQL 에 바인드 변수를 써서 하드 파싱을 줄인다
answerIndex: 2
reviewTarget:
  cardId: eip-db-c047
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

SQL 성능 튜닝 방법으로 적절하지 않은 것은?

## 해설

정답: ③

- ① 적절하다.
- ② 적절하다. 인덱스를 쓸 수 있게 된다.
- ③ 부적절하다. 필요 없는 열까지 읽고 전송해 비용이 늘고, 인덱스만으로 처리(커버링)할 기회도 줄어든다.
- ④ 적절하다.
