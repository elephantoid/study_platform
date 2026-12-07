---
id: eip-pl-c016
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.3
reviewTarget:
  cardId: eip-pl-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

예외 처리(try·catch·finally, 예외 종류, throw·throws)는 어떻게 동작하는가?

## 해설

**예외**는 실행 중에 생기는 비정상 상황(0으로 나누기, 배열 범위 초과, 파일 없음, 널 참조)이다. 예외 처리는 프로그램이 비정상 종료하지 않고 대응하게 한다.

```java
try {
    int r = 10 / 0;              // ArithmeticException
} catch (ArithmeticException e) {
    System.out.println("0으로 나눔");
} finally {
    System.out.println("항상 실행");  // 예외가 있든 없든 실행
}
```

- **처리 흐름**: try 에서 예외가 나면 남은 try 문장을 건너뛰고 맞는 catch 로 간다. finally 는 예외 발생 여부와 관계없이 실행된다(자원 해제용).
- **catch 순서**: 하위(구체적) 예외를 먼저, 상위(`Exception`)를 나중에 둔다.
- **Java 예외 분류**: 체크 예외(컴파일러가 처리를 강제, `IOException`), 언체크 예외(`RuntimeException`·`Error` 와 그 하위, 예: `NullPointerException`·`ArrayIndexOutOfBoundsException`·`ArithmeticException`·`OutOfMemoryError`).
- `throw` 는 예외를 **발생**시키고, `throws` 는 메서드가 예외를 **호출자에게 떠넘긴다**고 선언한다.
- **Python**: `try / except 예외 as e / else / finally`. `else` 는 try 가 끝까지 정상 실행됐을 때만(예외·`return`·`break`·`continue` 로 빠져나가지 않았을 때) 실행된다. 발생은 `raise`.
