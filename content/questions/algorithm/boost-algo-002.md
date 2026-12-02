---
id: boost-algo-002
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
- id: boost-algo-002-f1
  order: 1
  promptMd: 버블 정렬에 "한 pass 동안 교환이 없으면 멈춘다"는 조기 종료를 넣었습니다. 최선·최악의 비교 횟수는 각각 얼마인가요? 또 가장 큰 값 하나만 맨 앞에 잘못 놓인 배열과, 가장 작은 값 하나만 맨 뒤에 잘못 놓인 배열은 각각 몇 번의 pass가 필요한가요?
  hintKo: 큰 값과 작은 값이 한 pass에 몇 칸씩 움직이는지 따라가 보세요.
  rubricKeywords:
  - '최선: 정렬된 입력은 한 pass, N-1번 비교로 O(N)'
  - '최악: 역순 입력은 N(N-1)/2번 비교'
  - 맨 앞의 큰 값은 한 pass에 끝까지 이동해 2 pass로 끝남
  - 맨 뒤의 작은 값은 pass마다 한 칸씩만 이동해 N-1 pass 필요
  - 양방향으로 훑는 칵테일 셰이커 정렬로 완화
  modelAnswerKo: '최선은 이미 정렬된 입력입니다. 첫 pass에서 $N-1$번 비교하고 교환이 없으니 바로 멈춰 $O(N)$입니다. 최악은 역순 입력으로, 모든 pass에서 교환이 일어나 $N(N-1)/2$번 비교합니다.


    큰 값은 비교할 때마다 오른쪽으로 계속 밀려 한 pass에 맨 끝까지 갑니다. 그래서 `[N, 1, 2, ..., N-1]`은 첫 pass 뒤 정렬이 끝나고, 두 번째 pass에서 교환이 없음을 확인해 2 pass로 끝납니다. 반대로 작은 값은 pass마다 한 칸씩만 왼쪽으로 옵니다. `[2, 3, ..., N, 1]`에서 1이 맨 앞까지 가려면 $N-1$ pass가 필요하고 매 pass에 교환이 있어 일찍 멈추지도 못합니다. 이를 토끼와 거북이 문제라고 부르며, 왼쪽→오른쪽과 오른쪽→왼쪽을 번갈아 훑는 칵테일 셰이커 정렬이 작은 값도 빠르게 옮겨 완화합니다. 그래도 최악은 $O(N^2)$입니다.'
  maxScore: 10
- id: boost-algo-002-f2
  order: 2
  promptMd: 버블 정렬의 교환 횟수가 입력의 역순쌍(inversion) 개수와 정확히 같은 이유를 설명하고, 무작위 순열에서 평균 교환 횟수를 구하세요. 인접한 두 원소만 바꾸는 정렬은 모두 평균 $\Omega(N^2)$인 이유도 말해 보세요.
  hintKo: 인접한 두 원소를 바꾸면 역순쌍 개수가 얼마나 바뀌는지 세어 보세요.
  rubricKeywords:
  - 인접 교환 한 번은 그 두 원소의 순서만 바꿔 역순쌍을 정확히 1개 줄임
  - 순서가 어긋난 인접 쌍만 교환하고 끝에는 역순쌍 0개
  - 쌍마다 역순일 확률 1/2이라 평균 N(N-1)/4
  - 인접 교환 정렬은 역순쌍 수만큼 교환이 필요해 평균 Ω(N^2)
  modelAnswerKo: '인접한 두 원소를 바꾸면 그 두 원소 사이의 상대 순서만 바뀌고, 다른 어떤 쌍의 순서도 바뀌지 않습니다. 버블 정렬은 순서가 어긋난 인접 쌍만 바꾸므로 교환 한 번마다 역순쌍이 정확히 1개 줄고, 정렬이 끝나면 역순쌍은 0개입니다. 따라서 교환 횟수는 처음 역순쌍 개수 $I$와 같습니다.


    무작위 순열에서는 $N(N-1)/2$개의 쌍이 각각 1/2 확률로 역순이므로 기댓값은 $N(N-1)/4$입니다. 인접 교환은 한 번에 역순쌍을 최대 1개만 없애므로, 인접 교환만 쓰는 정렬은 어떤 방법이든 $I$번 이상 교환해야 하고 평균 $\Omega(N^2)$입니다. 퀵·힙 정렬이 빠른 이유는 멀리 떨어진 원소를 바꿔 한 번에 여러 역순쌍을 없애기 때문입니다.'
  maxScore: 10
- id: boost-algo-002-f3
  order: 3
  promptMd: 같은 $O(N^2)$인데도 실제 정렬 라이브러리는 작은 구간에서 버블 정렬이 아니라 삽입 정렬을 씁니다. 두 정렬의 메모리 쓰기 횟수와 거의 정렬된 입력에서의 동작을 비교해 이유를 설명하세요.
  hintKo: 둘 다 역순쌍만큼 원소를 옮기지만, 한 번 옮길 때 몇 번 쓰는지가 다릅니다.
  rubricKeywords:
  - 둘 다 원소 이동 횟수는 역순쌍 수와 같음
  - 버블은 교환마다 두 번 이상 쓰기, 삽입은 한 칸 밀기마다 한 번 쓰기
  - 삽입 정렬은 검사 없이도 O(N + I)로 적응적
  - 버블은 조기 종료가 있어도 뒤쪽의 작은 값 하나에 O(N^2) 비교
  modelAnswerKo: '두 정렬 모두 원소를 옮기는 횟수는 역순쌍 개수 $I$와 같습니다. 하지만 버블 정렬은 한 번 옮길 때마다 두 칸을 맞바꾸는 교환이라 쓰기가 두 번(임시 변수를 쓰면 세 번) 일어납니다. 삽입 정렬은 보통 넣을 값을 따로 들고 앞의 큰 값들을 한 칸씩 밀기만 하므로 이동마다 쓰기가 한 번이고, 마지막에 한 번 더 씁니다(삽입 정렬 카드의 코드는 읽기 쉽게 교환으로 썼지만 라이브러리 구현은 이렇게 밉니다).


    거의 정렬된 입력에서도 차이가 납니다. 삽입 정렬은 따로 검사하지 않아도 비교가 $O(N + I)$라 정렬된 입력에서 $O(N)$입니다. 버블 정렬은 조기 종료가 있어도 맨 뒤에 작은 값 하나만 있으면 $N-1$ pass가 필요해 $O(N^2)$번 비교합니다. 그래서 Timsort나 introsort 같은 라이브러리는 작은 구간에 삽입 정렬을 씁니다.'
  maxScore: 10
---

## 문제

버블 정렬은 어떻게 동작하나요? 시간 복잡도와, 한 바퀴(pass)가 끝날 때마다 무엇이 보장되는지 설명하세요.

## 해설

버블 정렬(Bubble Sort)은 배열의 0번부터 N-1번까지 탐색을 하면서 인접한 칸과 비교하여 swap을 하는 방식의 정렬 알고리즘이다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/8-algorithm/bubble-sort.png)

위의 과정이 버블 정렬을 1회 실시하고 나서의 결과이다. j번째 값과 j+1번째 값을 비교해서 만약 j번째 값이 더 크다면 swap을 해주는 식으로 동작한다.

> **시간 복잡도**

$$
O(N^2)
$$

> **파이썬 구현**

```python
def bubbleSort(alist):
    for passnum in range(len(alist)-1, 0, -1):
        for i in range(passnum):
            if alist[i] > alist[i+1]:
                temp = alist[i]
                alist[i] = alist[i+1]
                alist[i+1] = temp
```

**References**
- [[ 정렬 ] 버블정렬 (Bubble Sort) (C++) - 얍문's Coding World..](https://yabmoons.tistory.com/241)
- [버블정렬 - ratsgo's blog](https://ratsgo.github.io/data%20structure&algorithm/2017/11/05/bubblesort/)
- [6.7. The Bubble Sort - Problem Solving with Algorithms and Data Structures using Python](https://runestone.academy/runestone/books/published/pythonds/SortSearch/TheBubbleSort.html)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **한 pass가 보장하는 것**: pass가 끝날 때마다 남은 구간의 최댓값이 맨 뒤로 떠올라 자리가 확정된다. 그래서 다음 pass는 한 칸 짧은 구간만 보면 되고, 비교는 $(N-1) + (N-2) + \dots + 1 = N(N-1)/2$번이다.
- **조기 종료**: 한 pass 동안 교환이 한 번도 없으면 이미 정렬된 것이므로 멈춰도 된다. 이 검사를 넣으면 정렬된 입력에서 최선 $O(N)$이 된다. 위 구현에는 이 검사가 없어 입력과 상관없이 항상 $N(N-1)/2$번 비교한다.
- **안정성과 공간**: 앞의 값이 **더 클 때만** 바꾸므로 같은 값의 순서가 유지되는 안정 정렬이다. 제자리 정렬이라 보조 공간은 $O(1)$이다.
- **잘 쓰지 않는 이유**: 교환 횟수가 역순쌍(inversion) 개수와 같아 무작위 입력에서 평균 $N(N-1)/4$번 교환한다. 같은 $O(N^2)$인 삽입 정렬은 넣을 값을 따로 들고 앞의 값들을 한 칸씩 밀면 이동마다 한 번만 써서 실제로 더 빠르다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「Bubble Sort」_
