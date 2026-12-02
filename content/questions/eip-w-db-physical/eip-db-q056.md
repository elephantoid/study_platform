---
id: eip-db-q056
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.3
choices:
- 비동기 복제
- 동기 복제
- 콜드 스탠바이
- 일일 백업
answerIndex: 1
reviewTarget:
  cardId: eip-db-c031
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

주 DB 가 커밋 완료를 응답하기 전에 대기 DB 가 변경(로그)을 받아 저장했다는 확인을 기다리는 복제 방식은?

## 해설

정답: ②

- ① 먼저 커밋하고 나중에 보내므로 장애 시 최근 변경을 잃을 수 있다.
- ② 정답. 동기 복제다. 주 DB 만 고장 나면 커밋된 변경을 잃지 않아 RPO 를 0 에 가깝게 만들지만, 응답 지연이 늘어난다.
- ③ 대기 서버를 장애 뒤에 기동하는 구성이다. 복제 시점과는 별개다.
- ④ 백업 시점 이후의 변경은 잃는다.
