---
id: eip-pl-q015
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.3
choices:
- '2'
- '4'
- '6'
- '0'
answerIndex: 2
reviewTarget:
  cardId: eip-pl-c008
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
int counter(void) {
    static int n = 0;
    n += 2;
    return n;
}
int main(void) {
    counter();
    counter();
    printf("%d\n", counter());
    return 0;
}
```

## 해설

정답: ③

- ① static 변수가 매번 0 으로 다시 초기화된다고 본 경우다.
- ② 호출을 두 번만 센 값이다.
- ③ 정답. static 변수는 호출 사이에 값이 유지되므로 2 → 4 → 6 이 된다.
- ④ n 의 최초 초기값이다. 세 번째 호출은 이미 누적된 4 에 2 를 더한 6 을 돌려준다.
