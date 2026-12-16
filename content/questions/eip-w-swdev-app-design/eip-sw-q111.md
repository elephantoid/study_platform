---
id: eip-sw-q111
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.1.5
choices:
- 스탬프 결합도
- 자료 결합도
- 외부 결합도
- 내용 결합도
answerIndex: 3
reviewTarget:
  cardId: eip-sw-c016
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

한 모듈이 다른 모듈 내부의 데이터 구조를 직접 참조해 특정 필드의 값을 바꾸도록 설계되었다. 이때 두 모듈 사이의 결합도는?

## 해설

정답: ④

- ① 스탬프 결합도는 자료 구조 전체를 매개변수로 전달하고 일부만 사용하는 경우다.
- ② 자료 결합도는 필요한 데이터 항목만 매개변수로 전달하는 약한 결합이다.
- ③ 외부 결합도는 외부에서 정의한 형식·장치·통신 프로토콜에 여러 모듈이 의존하는 경우다.
- ④ 정답. 내용 결합도는 한 모듈이 다른 모듈의 내부 구현이나 데이터에 직접 접근하는 강한 결합이다.
