---
id: eip-sw-q025
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.1.4
choices:
- D 팬인 3, C 팬아웃 2
- D 팬인 2, C 팬아웃 2
- D 팬인 3, C 팬아웃 1
- D 팬인 0, C 팬아웃 1
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

호출 관계가 `A → B`, `A → C`, `B → D`, `C → D`, `C → E`, `E → D` 일 때 모듈 D 의 팬인(Fan-in)과 모듈 C 의 팬아웃(Fan-out)은?

## 해설

정답: ①

- ① 정답. D 를 호출하는 모듈은 B·C·E 로 3개, C 가 호출하는 모듈은 D·E 로 2개다.
- ② E → D 를 빠뜨렸다.
- ③ C → E 를 빠뜨렸다.
- ④ 화살표 방향을 뒤집어 D 의 팬아웃(0)과 C 의 팬인(1)을 셌다.
