---
id: eip-db-q015
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.4
choices:
- (지역, 상품), 총계
- (지역, 상품), 지역, 총계
- (지역, 상품), 지역, 상품, 총계
- 지역, 상품
answerIndex: 1
reviewTarget:
  cardId: eip-db-c008
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

GROUP BY ROLLUP(지역, 상품) 이 만드는 집계 수준을 모두 고른 것은?

## 해설

정답: ②

- ① 지역별 소계가 빠졌다.
- ② 정답. ROLLUP 은 오른쪽 열부터 하나씩 빼며 계층적으로 소계를 낸다.
- ③ 이것은 CUBE 의 결과다.
- ④ 상세 행 (지역, 상품)과 총계가 빠졌다.
