---
id: eip-pl-q036
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.2
choices:
- '7'
- '8'
- '9'
- '10'
answerIndex: 2
reviewTarget:
  cardId: eip-pl-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

페이지 프레임이 3개이고 처음에 모두 비어 있다. 참조 순서가 `1, 2, 3, 4, 1, 2, 5, 1, 2, 3, 4, 5` 일 때 FIFO 교체 알고리즘의 페이지 부재 횟수는?

## 해설

정답: ③

- ① 계산 실수다. 처음 3개를 채울 때의 부재 3회도 센다.
- ② 계산 실수다.
- ③ 정답. 1·2·3·4·1·2·5 에서 7번, 뒤의 1·2 는 적중, 3·4 에서 2번(5 는 적중) → 9번이다.
- ④ 같은 참조열을 프레임 4개로 돌린 FIFO 결과다(벨레이디 모순의 예).
