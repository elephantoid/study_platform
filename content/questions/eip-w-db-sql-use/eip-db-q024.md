---
id: eip-db-q024
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.4
choices:
- CHAR — 고정 길이라 길이가 일정한 값에 맞다
- VARCHAR — 고정 길이라 저장 공간이 일정하다
- FLOAT — 숫자로 된 코드는 실수로 저장해야 정확하다
- BLOB — 개인정보는 이진 타입으로 저장해야 한다
answerIndex: 0
reviewTarget:
  cardId: eip-db-c013
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

주민등록번호 앞자리처럼 길이가 항상 일정한 코드값을 저장할 때 알맞은 타입과 이유는?

## 해설

정답: ①

- ① 정답. 길이가 정해진 코드는 고정 길이 CHAR 가 자연스럽다.
- ② VARCHAR 는 가변 길이 타입이다.
- ③ 부동소수점은 오차가 생기고, 앞자리 0 이 사라질 수 있다.
- ④ BLOB 은 이미지·파일 같은 대용량 이진 데이터용이다. 보호는 암호화로 한다.
