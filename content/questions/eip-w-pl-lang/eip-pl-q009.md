---
id: eip-pl-q009
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.1
choices:
- '3.5'
- '3.0'
- '4.0'
- '3'
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 C 프로그램의 출력은?

```c
#include <stdio.h>
int main(void) {
    int a = 7, b = 2;
    double c = a / b;
    printf("%.1f\n", c);
    return 0;
}
```

## 해설

정답: ②

- ① `a / b` 는 정수끼리의 나눗셈이라 먼저 3 이 되고, 그 뒤에 double 로 바뀐다.
- ② 정답. 7 / 2 = 3(정수 나눗셈) → 3.0 으로 저장, `%.1f` 로 3.0 을 출력한다.
- ③ 반올림하지 않는다. 정수 나눗셈은 소수점을 버린다.
- ④ `%.1f` 는 소수 첫째 자리까지 출력한다.
