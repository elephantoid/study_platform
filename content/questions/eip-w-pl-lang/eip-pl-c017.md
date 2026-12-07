---
id: eip-pl-c017
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.4
reviewTarget:
  cardId: eip-pl-c001
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

라이브러리를 활용한 프로토타입은 무엇을 검증하며, C 의 함수 프로토타입과 JavaScript 의 프로토타입은 무엇인가?

## 해설

**라이브러리 활용 프로토타입**: 후보 라이브러리로 핵심 기능을 작게 시험 구현하고, 예시 입력과 예상 결과를 비교해 요구 기능을 구현할 수 있는지와 라이브러리가 적합한지 검증한다. 본 개발 전에 기술 위험을 줄인다.

**함수 프로토타입(C)** 은 함수의 **반환 타입·이름·매개변수 타입**을 알려 주는 선언이다. 보통 본체보다 먼저 쓴다(매개변수 타입을 적은 함수 정의도 그 뒤의 호출에는 프로토타입 역할을 한다).

```c
int add(int a, int b);   /* 프로토타입: 몸체 없이 세미콜론으로 끝난다 */

int main(void) { return add(1, 2); }

int add(int a, int b) { return a + b; }   /* 정의 */
```

- **필요한 이유**: 컴파일러는 위에서 아래로 읽으므로, 정의가 호출보다 뒤에 있으면 선언이 있어야 인자 개수·타입을 검사하고 올바르게 변환할 수 있다. 헤더 파일(.h)에 프로토타입을 모아 여러 소스 파일이 공유한다.
- 매개변수 이름은 생략할 수 있다: `int add(int, int);`

**프로토타입 기반 언어(JavaScript)**: 객체는 내부 프로토타입으로 다른 객체(또는 null)를 참조한다. 자기 속성에 없으면 프로토타입 체인을 따라 찾는다. `Object.create(p)` 는 p 를 프로토타입으로 연결한 새 객체를 만든다.

요구사항 확인용 시제품을 만드는 **프로토타입 모델**(개발 방법론)과도 구분한다.
