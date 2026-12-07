---
id: eip-db-q069
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.3.2
choices:
- 아무 문제 없이 인덱스를 그대로 사용한다
- 암시적 형 변환이 일어나 인덱스를 못 쓰거나 변환 오류가 날 수 있다
- 조인 문법 자체가 금지된다
- 두 테이블의 행 수가 자동으로 같아진다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c040
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

주문 테이블의 고객번호는 VARCHAR, 고객 테이블의 고객번호는 NUMBER 로 정의되어 있다. 두 테이블을 조인할 때 생길 수 있는 문제는?

## 해설

정답: ②

- ① 타입이 달라 한쪽 열을 변환해야 하므로 그 열의 인덱스를 쓰기 어렵다.
- ② 정답. 같은 의미의 칼럼은 타입·길이를 통일해야 한다.
- ③ 대부분의 DBMS 는 변환해서라도 실행한다.
- ④ 근거 없는 설명이다.
