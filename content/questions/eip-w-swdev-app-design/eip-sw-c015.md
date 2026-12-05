---
id: eip-sw-c015
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.1.4
reviewTarget:
  cardId: eip-sw-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

모듈화는 무엇이며 좋은 모듈의 조건(팬인·팬아웃, 결합도와 응집도)은 무엇인가?

## 해설

**모듈화**는 시스템을 독립적으로 개발·테스트·교체할 수 있는 작은 단위(모듈)로 나누는 것이다. 복잡도를 낮추고 재사용과 유지보수를 쉽게 한다.

**좋은 모듈의 조건**
- **결합도는 낮게, 응집도는 높게**(독립성 강화).
- 모듈 크기는 적당하게, 인터페이스는 단순하게.
- **팬인(Fan-in)**: 그 모듈을 **호출하는(상위)** 모듈 수. 높을수록 재사용이 잘 된 것이다.
- **팬아웃(Fan-out)**: 그 모듈이 **호출하는(하위)** 모듈 수. 너무 높으면 복잡도가 크다.
- 설계 기준: 팬인은 높이고 팬아웃은 낮춘다. 하나의 입구·출구. 단 팬인이 높은 모듈은 호출자가 많으므로 인터페이스를 바꿀 때 영향 범위를 먼저 살핀다.

팬인·팬아웃은 구조도(호출 관계 그래프)에서 화살표 방향으로 센다. 화살표 A → B 는 "A 가 B 를 호출"이므로 B 의 팬인 +1, A 의 팬아웃 +1.
