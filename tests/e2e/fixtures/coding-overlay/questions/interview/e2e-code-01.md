---
# e2e 전용 손코딩 카드 (tests/e2e/ai-interviewer.spec.ts "손코딩"). 비공개 오버레이(STUDY_PRIVATE_CONTENT_DIR)로만 읽힌다.
# 오버레이 카드는 비공개 출처를 써야 해서 cim-original 을 빌려 쓴다. 실제 학습 카드가 아니다.
id: e2e-code-01
topicId: algorithm
sourceId: cim-original
type: open
difficulty: intermediate
roles: [mle]
reviewTarget: { cardId: gyoogle-algo-015 }
status: draft
generation: { by: claude-code, model: claude-opus-5-5, at: 2027-01-01 }
scopeRefs: [c-two-pointer]
coding:
  pattern: 투 포인터
  problems:
    - { title: 정렬 배열 두 수의 합, selfMade: true, slug: pair_sum, keyIdea: 양 끝에서 합을 비교하며 좁힌다, time: 'O(n)', space: 'O(1)' }
coreAnswerKo: 정렬된 배열이면 양 끝에 포인터를 두고 합이 작으면 왼쪽을, 크면 오른쪽을 한 칸씩 옮긴다. 한 번 훑으므로 시간은 O(n), 추가 공간은 O(1) 이다. 해시를 쓰면 정렬이 없어도 O(n) 이지만 공간이 O(n) 든다.
pitfalls: [정렬되지 않은 배열에 그대로 쓴다]
references:
  - { title: "Two pointers technique", url: "https://en.wikipedia.org/wiki/Two-pointer_technique" }
rubric:
  mustHave: [투 포인터]
  criteria:
    - { id: c1, desc: 투 포인터 로 양 끝에서 좁히는 방법을 설명한다, points: 4 }
    - { id: c2, desc: 시간 O(n) 과 공간을 말한다, points: 3 }
    - { id: c3, desc: 정렬 이 전제라는 점을 말한다, points: 3 }
  modelAnswerKo: 정렬된 배열에서 투 포인터로 양 끝에서 좁힌다. 시간 O(n), 공간 O(1). 정렬이 전제다.
followUps:
  - { id: e2e-code-01-f1, order: 1, promptMd: 답이 없으면 무엇을 돌려주나요?, hintKo: 끝 조건, rubricKeywords: [None], modelAnswerKo: 포인터가 만나면 None 을 돌려준다, maxScore: 10 }
  - { id: e2e-code-01-f2, order: 2, promptMd: 정렬되지 않았다면?, hintKo: 해시, rubricKeywords: [해시], modelAnswerKo: 해시로 보수를 찾는다, maxScore: 10 }
  - { id: e2e-code-01-f3, order: 3, promptMd: 같은 값이 여러 개면?, hintKo: 중복, rubricKeywords: [중복], modelAnswerKo: 첫 쌍을 돌려준다, maxScore: 10 }
---

## 문제

오름차순으로 정렬된 정수 배열 `a` 와 `t` 가 주어진다. 합이 `t` 인 두 원소의 인덱스 `[i, j]` (`i < j`) 를 돌려주는 `pair_sum(a, t)` 를 쓰고, 없으면 `None` 을 돌려주세요.

## 해설

양 끝에서 시작해 합이 작으면 왼쪽 포인터를, 크면 오른쪽 포인터를 옮긴다.

```python
def pair_sum(a, t):
    lo, hi = 0, len(a) - 1
    while lo < hi:
        s = a[lo] + a[hi]
        if s == t:
            return [lo, hi]
        if s < t:
            lo += 1
        else:
            hi -= 1
    return None
```
