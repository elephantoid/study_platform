---
id: eip-pl-q029
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.2
choices:
- 26 1a
- 32 1a
- 32 26
- 1a 32
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c015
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
    unsigned int n = 26;
    printf("%o %x\n", n, n);
    return 0;
}
```

## 해설

정답: ②

- ① %o 는 8진수다.
- ② 정답. 26 은 8진수 32, 16진수 1a 다.
- ③ %x 는 16진수다.
- ④ 8진수와 16진수 순서를 바꿨다.
