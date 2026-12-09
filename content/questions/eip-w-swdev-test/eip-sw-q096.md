---
id: eip-sw-q096
topicId: eip-w-swdev-test
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.3.1
choices:
- 힙 정렬
- 병합 정렬
- 퀵 정렬
- 기수 정렬
answerIndex: 2
reviewTarget:
  cardId: eip-sw-c056
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

평균 실행 시간은 n log n 차수(Θ(n log n))지만 최악 실행 시간은 n² 차수(Θ(n²))가 되는 정렬 알고리즘은?

## 해설

정답: ③

- ① 최악에도 Θ(n log n) 이다.
- ② 최악에도 Θ(n log n) 이다.
- ③ 정답. 이미 정렬된 입력에서 끝 원소를 피벗으로 고르는 경우처럼 매번 최솟값이나 최댓값이 피벗이 되어 분할이 한쪽으로 치우치면 Θ(n²) 이 된다.
- ④ 자릿수 d 에 비례하는 O(dn) 이다.
