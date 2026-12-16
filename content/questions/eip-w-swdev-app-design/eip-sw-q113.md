---
id: eip-sw-q113
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.2.2
choices:
- 어댑터(Adapter)
- 전략(Strategy)
- 중재자(Mediator)
- 데코레이터(Decorator)
answerIndex: 2
reviewTarget:
  cardId: eip-sw-c019
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '2차 재검수: Gemini 1차 지적 반영본 확인 (Gemini 주간 한도로 코디네이터 결정에 따라 Sonnet)'
  at: '2026-12-17'
---

## 문제

여러 동료 객체가 서로를 직접 참조하며 복잡하게 통신하는 대신, 전담 객체 하나를 두고 객체 간 상호작용과 의존 관계를 그 객체에 모아 캡슐화하도록 설계했다. 이 디자인 패턴은?

## 해설

정답: ③

- ① 어댑터는 호환되지 않는 인터페이스를 함께 사용할 수 있도록 변환한다.
- ② 전략은 교체 가능한 알고리즘군을 캡슐화한다.
- ③ 정답. 중재자는 객체 간 직접 참조를 줄이고 상호작용을 중재하는 객체를 둔다.
- ④ 데코레이터는 객체에 동적으로 책임을 덧붙인다.
