---
id: eip-sw-q103
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.1.2
choices:
- 두 시스템 중 하나의 코드 체계를 즉시 삭제한다
- 코드 매핑 규칙(1 ↔ M, 2 ↔ F)을 정의한다
- 성별 항목을 인터페이스에서 제외한다
- 값의 길이가 같으므로 그대로 전송한다
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c060
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

송신 시스템은 남성을 '1', 여성을 '2' 로 기록하고, 수신 시스템은 남성을 'M', 여성을 'F' 로 기록한다. 인터페이스 데이터 표준을 확인할 때 해야 할 일로 가장 알맞은 것은?

## 해설

정답: ②

- ① 운영 중인 코드 체계를 삭제하는 것은 데이터 표준 확인 작업이 아니다.
- ② 정답.
- ③ 필요한 업무 데이터를 빼면 안 된다.
- ④ 코드 길이가 같아도 같은 의미를 서로 다른 값으로 표현하므로 수신 시스템의 코드로 변환해야 한다.
