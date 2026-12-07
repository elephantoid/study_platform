---
id: eip-db-q005
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.4
choices:
- 커서 — OPEN → FETCH → CLOSE
- 트리거 — FETCH → OPEN → CLOSE
- 커서 — FETCH → OPEN → CLOSE
- 뷰 — OPEN → CLOSE → FETCH
answerIndex: 0
reviewTarget:
  cardId: eip-db-c004
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

절차형 SQL 에서 여러 행을 돌려주는 SELECT 결과를 한 행씩 처리할 때 쓰는 것과, 그 처리 순서가 바르게 짝지어진 것은?

## 해설

정답: ①

- ① 정답. 커서를 선언한 뒤 열고(OPEN), 한 행씩 읽고(FETCH), 닫는다(CLOSE).
- ② 트리거는 이벤트로 실행되는 객체이고, 순서도 틀렸다.
- ③ 열기 전에는 읽을 수 없다.
- ④ 뷰는 가상 테이블이고 행 단위 순회 도구가 아니다.
