---
id: eip-pl-q017
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.4
choices:
- 8 14 6
- 8 14 4
- 10 12 2
- 2 22 6
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c009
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
    int a = 12, b = 10;
    printf("%d %d %d\n", a & b, a | b, a ^ b);
    return 0;
}
```

## 해설

정답: ①

- ① 정답. 12 = 1100, 10 = 1010 → AND 1000(8), OR 1110(14), XOR 0110(6).
- ② XOR 결과를 잘못 계산했다.
- ③ 비트 연산이 아니라 원래 값을 나열한 것과 비슷하다.
- ④ 덧셈·뺄셈과 혼동했다.
