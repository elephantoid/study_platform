---
id: eip-sw-q097
topicId: eip-w-swdev-test
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.3.1
choices:
- '1'
- '2'
- '3'
- '6'
answerIndex: 2
reviewTarget:
  cardId: eip-sw-c056
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 Python 코드는 정렬된 리스트에서 이진 탐색으로 값 37 을 찾는다. 가운데 원소를 확인한 횟수인 count 는 얼마가 출력되는가?

```python
data = [3, 8, 15, 21, 29, 37, 42, 50, 61]
lo, hi, count = 0, len(data) - 1, 0
while lo <= hi:
    mid = (lo + hi) // 2
    count += 1
    if data[mid] == 37:
        break
    if data[mid] < 37:
        lo = mid + 1
    else:
        hi = mid - 1
print(count)
```

## 해설

정답: ③

- ① 처음 확인하는 가운데 원소는 29 다.
- ② 두 번째로 확인하는 원소는 42 다.
- ③ 정답. 인덱스 4(29) → 6(42) → 5(37) 를 확인하므로 count 는 3이다. (`==`·`<` 비교 연산 수로 세면 5회다.)
- ④ 앞에서부터 차례로 찾는 순차 탐색의 확인 횟수다.
