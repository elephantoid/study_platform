---
id: eip-sw-q028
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
- 외부 결합도
- 공통 결합도
- 내용 결합도
- 스탬프 결합도
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

여러 모듈이 같은 전역 변수를 참조하고 갱신할 때의 결합도는?

## 해설

정답: ②

- ① 외부에서 선언한 형식·장치 인터페이스 등을 참조하는 경우다.
- ② 정답.
- ③ 다른 모듈의 내부를 직접 참조·변경하는 경우다.
- ④ 자료 구조를 매개변수로 넘기는 경우다.
