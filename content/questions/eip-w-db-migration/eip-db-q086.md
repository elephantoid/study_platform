---
id: eip-db-q086
topicId: eip-w-db-migration
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.3.1
choices:
- 형식 오류
- 참조 오류(고아 레코드)
- 중복
- 결측
answerIndex: 1
reviewTarget:
  cardId: eip-db-c054
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

주문 레코드의 고객번호가 고객 테이블에 존재하지 않는 경우는 어떤 정제 대상인가?

## 해설

정답: ②

- ① 값의 형식 문제가 아니다.
- ② 정답. 참조하는 부모가 없는 고아 레코드다. 그대로 적재하면 외래키 제약에 걸린다.
- ③ 같은 레코드가 여러 번 있는 문제가 아니다.
- ④ 값은 있으나 참조 대상이 없다.
