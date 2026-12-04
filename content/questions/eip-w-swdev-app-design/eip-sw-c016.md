---
id: eip-sw-c016
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.1.5
reviewTarget:
  cardId: eip-sw-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

결합도의 종류를 약한 것부터 강한 것까지 어떻게 나열하는가?

## 해설

**결합도(Coupling)** 는 모듈 사이의 **상호 의존 정도**다. 낮을수록 좋다.

약함(좋음) → 강함(나쁨):

| 결합도 | 뜻 |
|---|---|
| **자료(Data)** | 필요한 자료(값)만 매개변수로 주고받는다 |
| **스탬프(Stamp)** | 배열·레코드 같은 **자료 구조**를 통째로 넘긴다(일부만 써도) |
| **제어(Control)** | 다른 모듈의 처리 흐름을 바꾸는 **제어 신호(플래그)** 를 넘긴다 |
| **외부(External)** | 한 모듈이 외부에 공개한 변수를 다른 모듈이 참조하거나, 외부에서 정한 데이터 형식·통신 프로토콜·장치 인터페이스를 함께 쓴다 |
| **공통(Common)** | **전역 변수**를 여러 모듈이 함께 쓴다 |
| **내용(Content)** | 한 모듈이 다른 모듈의 **내부를 직접** 참조·변경한다(분기 등) |

외우는 순서: "**자·스·제·외·공·내**".
제어 결합에서는 하위 모듈이 상위 모듈에 처리 방법을 알려 주는 권리 전도 현상이 생길 수 있다.
