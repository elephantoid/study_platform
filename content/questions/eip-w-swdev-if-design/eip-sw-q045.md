---
id: eip-sw-q045
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.3.3
choices:
- 재전송할 때마다 새 거래 번호를 붙인다
- 재전송에도 같은 거래 고유 번호를 쓰고, 수신 측에서 이미 처리한 거래의 재반영을 막는다
- 오류 로그를 남기지 않는다
- 수신 시스템의 무결성 제약조건을 모두 해제한다
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c026
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 오류를 재전송으로 처리할 때 같은 데이터가 수신 시스템에 두 번 반영되지 않도록 하는 방법으로 가장 알맞은 것은?

## 해설

정답: ②

- ① 새 번호를 붙이면 수신 측이 중복을 구분할 수 없다.
- ② 정답. 수신 측이 거래 번호별로 업무 데이터가 한 번만 반영되도록 처리한다(멱등성).
- ③ 로그가 없으면 원인 분석과 재처리가 어렵다.
- ④ 무결성을 해제하면 잘못된 데이터가 들어온다.
