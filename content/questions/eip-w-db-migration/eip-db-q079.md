---
id: eip-db-q079
topicId: eip-w-db-migration
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.1.1
choices:
- 기준 데이터가 더 크기 때문이다
- 거래 데이터의 외래키가 기준 데이터를 참조하므로 참조 무결성을 지키기 위해서다
- 기준 데이터는 암호화가 필요 없기 때문이다
- 거래 데이터는 전환 대상이 아니기 때문이다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c048
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

초기 데이터를 적재할 때 코드·조직 같은 기준 데이터를 거래 데이터보다 먼저 넣는 주된 이유는?

## 해설

정답: ②

- ① 보통 기준 데이터가 더 작다.
- ② 정답. 참조되는 쪽이 먼저 있어야 한다.
- ③ 적재 순서와 무관하다.
- ④ 거래 데이터도 전환 대상이다.
