---
id: eip-db-q071
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.3.4
choices:
- 조회 성능을 높이려고 의도적으로 중복을 허용한다
- 적용 전에 인덱스·클러스터링·뷰 같은 다른 방법을 먼저 검토한다
- 반정규화를 하면 데이터 일관성을 유지하는 비용이 사라진다
- 자주 계산하는 합계를 파생 칼럼으로 미리 저장하는 것도 반정규화다
answerIndex: 2
reviewTarget:
  cardId: eip-db-c042
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

반정규화에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ③

- ① 옳다.
- ② 옳다.
- ③ 틀리다. 중복이 생기므로 일관성 유지 비용(트리거·배치 동기화)이 오히려 늘어난다.
- ④ 옳다. 파생 칼럼 추가 기법이다.
