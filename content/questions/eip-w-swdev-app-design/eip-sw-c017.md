---
id: eip-sw-c017
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.1.6
reviewTarget:
  cardId: eip-sw-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

응집도의 종류를 강한 것부터 약한 것까지 어떻게 나열하는가?

## 해설

**응집도(Cohesion)** 는 한 모듈 **내부 요소들이 하나의 기능을 위해 서로 관련된 정도**다. 높을수록 좋다.

강함(좋음) → 약함(나쁨):

| 응집도 | 뜻 |
|---|---|
| **기능적(Functional)** | 모든 요소가 **하나의 기능**만 수행 |
| **순차적(Sequential)** | 한 요소의 **출력이 다음 요소의 입력**으로 쓰인다 |
| **교환(통신)적(Communicational)** | **같은 입력 자료를 쓰거나 같은 출력 자료를 만드는** 서로 다른 기능이 모여 있다 |
| **절차적(Procedural)** | 여러 기능이 **정해진 순서**로 실행된다(자료 공유 없이도) |
| **시간적(Temporal)** | **같은 시점**에 실행되는 기능이 모였다(초기화 모듈) |
| **논리적(Logical)** | 입력 처리·오류 처리처럼 **같은 범주**의 처리가 모였다(흔히 플래그로 하나를 골라 실행한다) |
| **우연적(Coincidental)** | 서로 관련 없는 요소가 모였다 |

외우는 순서: "**기·순·교·절·시·논·우**". 결합도는 낮을수록, 응집도는 높을수록 좋다.
