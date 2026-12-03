---
id: boost-algo-003
topicId: algorithm
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- agent
reviewTarget:
  noteId: boost-algo-index
status: draft
generation:
  by: claude-code
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-02'
followUps:
- id: boost-algo-003-f1
  order: 1
  promptMd: 선택 정렬이 불안정 정렬인 이유를 구체적인 입력으로 보이세요. 같은 값 중 어느 것을 최댓값으로 고르는지만 바꾸면 안정 정렬이 되나요? 안정 정렬로 만들려면 무엇을 바꿔야 하고 그 대가는 무엇인가요?
  hintKo: 교환으로 밀려나는 쪽 원소가 어디로 가는지 보세요.
  rubricKeywords:
  - '반례: 먼 거리 교환으로 같은 값의 순서가 뒤집힘'
  - '고르는 기준만 바꿔서는 해결되지 않음(예: [2a, 2b, 3, 1a, 1b], 교환으로 밀려나는 원소가 같은 값을 건너뜀)'
  - 교환 대신 사이의 원소를 한 칸씩 밀고 끼워 넣음
  - 쓰기 횟수가 O(N^2)로 늘어 선택 정렬의 장점이 사라짐
  - 연결 리스트에서는 노드를 떼어 붙여 쓰기 부담 없이 안정
  modelAnswerKo: '`[2a, 2b, 1]`을 맨 뒤부터 채우는 선택 정렬로 정렬하면 처음 만난 최댓값 `2a`가 맨 뒤의 `1`과 바뀌어 `[1, 2b, 2a]`가 됩니다. 같은 값이면 마지막 것을 고르도록 바꾸면 이 입력은 안정해지지만, 해결되지는 않습니다. `[2a, 2b, 3, 1a, 1b]`는 처음 것을 고르는 규칙이면 `[1b, 1a, 2b, 2a, 3]`, 마지막 것을 고르는 규칙이면 `[1b, 1a, 2a, 2b, 3]`이 되어 어느 규칙으로도 순서가 뒤집힙니다. 첫 pass에서 `3`과 맨 뒤의 `1b`가 바뀌면서 `1b`가 `1a`를 건너뛰기 때문입니다. 문제는 고르는 값이 아니라, 교환으로 밀려난 원소가 같은 값들을 건너뛰어 먼 곳으로 간다는 데 있습니다.


    안정 정렬로 만들려면 교환하지 말고 고른 값을 빼낸 뒤 그 사이의 원소들을 한 칸씩 밀어 끼워 넣어야 합니다. 그러면 쓰기가 $O(N^2)$로 늘어 쓰기가 $O(N)$이라는 선택 정렬의 장점이 사라집니다. 연결 리스트라면 노드를 떼어 붙이기만 하면 되므로 쓰기 부담 없이 안정 정렬로 만들 수 있습니다.'
  maxScore: 10
- id: boost-algo-003-f2
  order: 2
  promptMd: 선택 정렬의 비교 횟수가 입력과 상관없이 항상 $N(N-1)/2$번인 이유를 설명하세요. 한 pass에서 최솟값과 최댓값을 함께 찾으면 전체 비교 횟수는 대략 어떻게 달라지나요?
  hintKo: m개 중 최댓값을 찾을 때 최댓값이 아닌 원소는 적어도 한 번씩 져야 합니다. 두 개씩 묶어 먼저 비교해 보세요.
  rubricKeywords:
  - m개 중 최댓값 찾기는 정확히 m-1번 비교(최댓값이 아닌 원소는 한 번 이상 져야 함)
  - 합이 (N-1)+...+1 = N(N-1)/2
  - 쌍으로 묶으면 2개당 3번 비교, pass마다 2개 확정
  - 전체 약 3N^2/8번으로 약 25% 감소, 여전히 Θ(N^2)
  modelAnswerKo: '$m$개 중 최댓값을 확정하려면 최댓값이 아닌 $m-1$개가 모두 한 번 이상 비교에서 져야 하므로 $m-1$번 비교가 필요하고, 선형 탐색은 정확히 그만큼 비교합니다. 입력이 어떻든 남은 구간 크기가 $N, N-1, \dots, 2$로 줄어들므로 합은 $N(N-1)/2$입니다.


    최솟값과 최댓값을 함께 찾을 때는 원소를 두 개씩 묶어 먼저 서로 비교하고, 큰 쪽은 현재 최댓값과, 작은 쪽은 현재 최솟값과 비교합니다. 두 원소에 3번이므로 크기 $m$인 구간에 약 $3m/2$번이고, pass마다 양 끝 두 자리를 확정하므로 구간 크기가 $N, N-2, N-4, \dots$로 줄어듭니다. 합은 약 $\frac{3}{2} \cdot \frac{N^2}{4} = \frac{3N^2}{8}$번으로 $N^2/2$보다 약 25% 적지만 여전히 $\Theta(N^2)$입니다.'
  maxScore: 10
- id: boost-algo-003-f3
  order: 3
  promptMd: 쓰기 비용이 비교 비용보다 훨씬 큰 저장 장치에서 정렬해야 합니다. 선택 정렬이 버블·삽입 정렬보다 유리한 이유를 쓰기 횟수로 설명하고, 원소마다 최종 위치에 많아야 한 번만 쓰는 정렬이 있다면 무엇인지 말해 보세요.
  hintKo: 선택 정렬의 교환 횟수와, 원소를 제자리로 바로 보내는 순환(cycle)을 떠올려 보세요.
  rubricKeywords:
  - 선택 정렬은 교환 N-1번이라 쓰기 O(N)
  - 버블·삽입 정렬은 쓰기가 역순쌍 수만큼 최악 O(N^2)
  - 사이클 정렬(cycle sort)은 원소를 최종 위치에 많아야 한 번 씀
  - 대가로 비교는 여전히 Θ(N^2)
  modelAnswerKo: '선택 정렬은 pass마다 교환을 한 번만 하므로 교환이 $N-1$번, 쓰기는 $O(N)$입니다. 버블·삽입 정렬은 역순쌍 수만큼 원소를 옮기므로 최악 $O(N^2)$번 씁니다. 비교가 $\Theta(N^2)$으로 같아도 쓰기가 지배적인 비용이면 선택 정렬이 낫습니다.


    쓰기를 더 줄이려면 사이클 정렬(cycle sort)을 씁니다. 각 원소에 대해 자기보다 작은 원소 수를 세어 최종 위치를 구하고, 그 자리에 있던 원소를 꺼내 다시 그 원소의 자리를 찾아가는 순환을 따라 바로 씁니다. 이미 제자리인 원소는 쓰지 않으므로 원소마다 많아야 한 번 쓰고, 이는 쓰기 횟수 면에서 최적입니다. 대가로 비교는 여전히 $\Theta(N^2)$입니다.'
  maxScore: 10
---

## 문제

선택 정렬은 어떻게 동작하나요? 비교 횟수와 교환(swap) 횟수를 버블 정렬과 비교해 설명하세요.

## 해설

선택 정렬(Selection Sort)은 위치 변경 횟수를 줄여, 버블 정렬을 일부 개선한 기법이다. 주어진 배열 중에 최댓값을 찾아 정렬되지 않은 배열의 맨 뒤의 값과 자리를 바꾸어나가는 정렬 알고리즘이다. 배열의 맨 뒤부터 차례로 정렬이 된다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/8-algorithm/selection-sort.png)

버블 정렬은 왼쪽에 있는 값이 비교 대상인 오른쪽에 있는 값보다 크면 자리를 바꿔줬는데 반해, 선택 정렬은 일단 최댓값(혹은 최솟값)을 찾은 뒤에야 이 값을 정해진 위치로 보내주게 된다. 다시 말해 비교 횟수 측면에서는 버블 정렬과 선택 정렬이 같고 둘 모두 $O(n^2)$의 계산 복잡성을 갖지만 자리 이동(swap)측면에서는 선택 정렬이 효율적이다.

> **시간 복잡도**

$$
O(N^2)
$$

> **파이썬 구현**

```python
def selectionSort(alist):
   for fillslot in range(len(alist)-1, 0, -1):
       positionOfMax = 0
       for location in range(1, fillslot+1):
           if alist[location] > alist[positionOfMax]:
               positionOfMax = location

       temp = alist[fillslot]
       alist[fillslot] = alist[positionOfMax]
       alist[positionOfMax] = temp
```

**References**
- [[ 정렬 ] 선택 정렬 (Selection Sort) (C++) - 얍문's Coding World..](https://yabmoons.tistory.com/242)
- [선택정렬 - ratsgo's blog](https://ratsgo.github.io/data%20structure&algorithm/2017/11/06/selectionsort/)
- [6.8. The Selection Sort - Problem Solving with Algorithms and Data Structures using Python](https://runestone.academy/runestone/books/published/pythonds/SortSearch/TheSelectionSort.html)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **비교와 교환 횟수**: 최댓값을 찾는 비교는 입력과 상관없이 항상 $N(N-1)/2$번이라 최선·평균·최악이 모두 $O(N^2)$이다. 교환은 pass마다 한 번이라 $N-1$번이다. 버블 정렬의 교환은 역순쌍 수만큼이라 최악 $N(N-1)/2$번이다.
- **불안정 정렬**: 먼 거리 교환 때문에 같은 값의 순서가 바뀔 수 있다. 위 코드로 `[2a, 2b, 1]`을 정렬하면, 첫 pass에서 최댓값으로 먼저 만난 `2a`가 맨 뒤의 `1`과 바뀌어 결과가 `[1, 2b, 2a]`가 된다.
- **쓸모**: 교환(쓰기)이 비교보다 훨씬 비쌀 때 쓰기 횟수를 $O(N)$으로 묶을 수 있다. 제자리 정렬이라 보조 공간은 $O(1)$이다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「Selection Sort」_
