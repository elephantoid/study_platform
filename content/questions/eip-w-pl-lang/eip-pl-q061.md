---
id: eip-pl-q061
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
- 1 2
- 1 1
- 0 2
- 0 1
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c009
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '2차 재검수: Gemini 1차 지적 반영본 확인 (Gemini 주간 한도로 코디네이터 결정에 따라 Sonnet)'
  at: '2026-12-17'
---

## 문제

다음 C 프로그램의 출력은?

```c
#include <stdio.h>

int main(void) {
    int n = 0;
    int r = (n++ == 0) && (n++ == 1);
    printf("%d %d\n", r, n);
    return 0;
}
```

## 해설

정답: ①

- ① 정답. 첫 비교가 참이므로 오른쪽 비교도 실행되고, 두 비교 모두 참이 되어 r은 1, n은 2가 된다.
- ② 왼쪽 비교 뒤에도 오른쪽 비교가 실행되므로 n이 1에 머물지 않는다.
- ③ 두 번째 비교도 참이므로 r은 0이 아니다.
- ④ 왼쪽이 참이라 단락 평가가 일어나지 않고 오른쪽 비교도 실행된다. n은 2가 되고 두 비교가 모두 참이므로 r은 1이다.
