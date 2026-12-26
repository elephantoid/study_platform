---
id: eip-sw-q117
topicId: eip-w-swdev-test
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.1.1
choices:
- 경험 기반 테스트
- 명세 기반 테스트
- 구조 기반 테스트
- 변경 관련 테스트
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c049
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

테스트 대상 프로그램의 소스 코드나 제어 흐름을 참조하지 않고, 정의된 요구사항과 기능의 입출력 관계를 기준으로 테스트 케이스를 도출하는 접근법은?

## 해설

정답: ②

- ① 경험 기반 테스트는 테스터의 경험과 지식에 따라 테스트를 설계한다.
- ② 정답. 명세 기반 테스트는 요구사항·명세에서 테스트 조건과 입력을 도출해 외부 동작을 확인한다.
- ③ 구조 기반 테스트는 코드와 제어 흐름 등 내부 구조를 기준으로 테스트를 설계한다.
- ④ 변경 관련 테스트는 변경으로 생긴 결함이나 기존 기능의 회귀 여부를 확인한다.
