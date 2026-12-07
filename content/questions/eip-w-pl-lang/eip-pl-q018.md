---
id: eip-pl-q018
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
- 12 28
- 13 24
- 12 24
- 11 28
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
    int x = 5;
    int y = x++;
    y = ++x + y;
    printf("%d %d\n", y, x << 2);
    return 0;
}
```

## 해설

정답: ①

- ① 정답. `y = x++` 는 5 를 넣고 x 를 6 으로, `++x` 는 x 를 7 로 만든 뒤 7 을 쓰므로 y = 7 + 5 = 12. x << 2 = 7 × 4 = 28.
- ② 처음 y 를 6 으로 보고 7 을 더했고(13), 시프트할 때 x 를 6 으로 봤다(24).
- ③ x 가 두 번 증가한 것을 시프트에 반영하지 않았다(6 << 2 = 24).
- ④ `++x` 가 돌려주는 7 대신 증가 전 값 6 을 써서 6 + 5 = 11 로 계산했다.

한 식 안에서 같은 변수를 두 번 바꾸는 `x++ + ++x` 같은 코드는 C 표준에서 정의되지 않은 동작이라 문장을 나눠 썼다.
