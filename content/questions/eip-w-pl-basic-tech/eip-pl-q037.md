---
id: eip-pl-q037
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
- '5'
- '6'
- '7'
- '8'
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

페이지 프레임이 3개이고 처음에 비어 있다. 참조 순서가 `7, 0, 1, 2, 0, 3, 0, 4` 일 때 LRU 교체 알고리즘의 페이지 부재 횟수는?

## 해설

정답: ②

- ① 7·0·1 의 첫 적재도 부재로 센다.
- ② 정답. 7·0·1·2 에서 4번, 0 은 적중, 3 에서 1번(1 교체), 0 은 적중, 4 에서 1번(2 교체) → 6번이다.
- ③ 두 번의 0 재참조 중 한 번을 부재로 잘못 센 결과다(둘 다 적중이다).
- ④ 모든 참조를 부재로 센 결과다.
