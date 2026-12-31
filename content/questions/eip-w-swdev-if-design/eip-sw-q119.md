---
id: eip-sw-q119
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.1.1
choices:
- 주문 시스템은 주문이 확정되면 주문 번호와 금액을 회계 시스템으로 보낸다
- 회계 시스템은 형식 오류가 있는 데이터를 받으면 주문 시스템에 재전송을 요청한다
- 회계 시스템은 주문 번호로 해당 주문의 전표를 조회할 수 있어야 한다
- 주문 확정 데이터는 송신 후 3초 이내에 회계 시스템에 반영되어야 한다
answerIndex: 3
reviewTarget:
  cardId: eip-sw-c020
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: ISO/IEC/IEEE 29148:2018 — 요구사항 유형(기능·성능·품질·인터페이스 요구사항)
- kind: other
  ref: Ian Sommerville, Software Engineering, 10th ed. (2015) §4.1 — 기능 요구사항과 비기능
    요구사항(성능 포함)
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 2차에서 PASS (이전 회차 지적은 모두 반영)
---

## 문제

주문 시스템과 회계 시스템 사이의 인터페이스 요구사항 중 비기능 요구사항에 해당하는 것은?

## 해설

정답: ④

- ① 주고받을 데이터와 동작을 정하는 기능 요구사항이다.
- ② 오류가 났을 때 수행할 동작을 정한 기능 요구사항이다.
- ③ 시스템이 제공해야 할 기능(조회)이므로 기능 요구사항이다.
- ④ 정답. 반영 시간은 시스템이 '무엇을 하느냐'가 아니라 '얼마나 빨리 하느냐'(성능)를 정한다. 교재 분류에서 성능은 비기능 요구사항이다.
