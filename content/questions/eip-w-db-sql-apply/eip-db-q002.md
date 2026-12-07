---
id: eip-db-q002
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.1
choices:
- BEFORE INSERT, 문장 단위
- AFTER INSERT, FOR EACH ROW
- INSTEAD OF INSERT, FOR EACH ROW
- AFTER DELETE, 문장 단위
answerIndex: 1
reviewTarget:
  cardId: eip-db-c001
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

주문 테이블에 행이 들어올 때마다 재고 테이블의 수량을 줄이려 한다. 주문 1건마다 한 번씩, 삽입이 끝난 뒤 실행되는 트리거 설정으로 가장 알맞은 것은?

## 해설

정답: ②

- ① 실행 시점이 삽입 전이고, 여러 행을 한 문장으로 넣으면 한 번만 실행된다.
- ② 정답. 삽입이 끝난 뒤(AFTER) 행마다(FOR EACH ROW) 실행되므로 `NEW.수량` 으로 재고를 줄일 수 있다.
- ③ `INSTEAD OF` 는 원래 삽입을 대신 처리하는 트리거로 주로 뷰에 단다. 삽입이 끝난 뒤 실행되는 설정이 아니다.
- ④ 이벤트가 삭제다.
