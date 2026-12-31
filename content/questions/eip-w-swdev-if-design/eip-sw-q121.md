---
id: eip-sw-q121
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.2.2
choices:
- 중간 연계 솔루션이 없어 구성이 단순하지만, 송수신 시스템이 서로의 구조에 직접 의존해 결합도가 높아진다
- EAI 나 ESB 같은 연계 솔루션을 거쳐 데이터를 주고받는다
- 이기종 시스템을 다양한 프로토콜로 연계하기 쉽다
- 송수신 시스템 한쪽을 바꿔도 다른 시스템에 영향이 거의 없다
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c023
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: Gregor Hohpe, Bobby Woolf, Enterprise Integration Patterns (2003) — Shared
    Database·직접 연결과 Messaging·중개 방식의 결합도 비교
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

송신 시스템과 수신 시스템을 DB 링크나 DB 커넥션 풀로 직접 연결하는 직접 연계 방식의 특징으로 옳은 것은?

## 해설

정답: ①

- ① 정답. 중계 계층이 없으니 구성이 단순하고 중계 단계만큼의 지연이 없다. 대신 한쪽의 테이블·형식이 바뀌면 다른 쪽도 고쳐야 할 만큼 결합도가 높다.
- ② 연계 솔루션을 거치면 간접 연계 방식이다.
- ③ 여러 이기종 환경을 묶기 쉬운 것은 EAI·ESB 같은 연계 솔루션을 쓰는 간접 연계의 장점이다.
- ④ 중간 계층이 변경을 흡수하는 간접 연계의 특징이다. 직접 연계는 반대로 영향이 크다.
