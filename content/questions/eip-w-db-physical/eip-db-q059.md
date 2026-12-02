---
id: eip-db-q059
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.5
choices:
- MAC
- DAC
- RBAC
- 벨-라파둘라
answerIndex: 1
reviewTarget:
  cardId: eip-db-c033
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

객체의 소유자가 다른 사용자에게 접근 권한을 자기 판단으로 주고 회수하는 접근통제 모델은?

## 해설

정답: ②

- ① 보안 등급에 따라 시스템이 강제하므로 소유자가 바꿀 수 없다.
- ② 정답. 임의적 접근통제(DAC)다. SQL 의 GRANT/REVOKE 가 대표적이다.
- ③ 역할에 권한을 묶어 중앙에서 관리한다.
- ④ MAC 계열의 기밀성 모델이다.
