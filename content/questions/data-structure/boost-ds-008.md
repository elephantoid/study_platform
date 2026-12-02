---
id: boost-ds-008
topicId: data-structure
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- agent
reviewTarget:
  noteId: boost-ds-index
status: draft
generation:
  by: claude-code
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-02'
followUps:
- id: boost-ds-008-f1
  order: 1
  promptMd: 원형 큐에서 비어 있는 상태와 가득 찬 상태를 구별하는 방법을 두 가지 이상 설명하고 장단점을 비교하세요.
  hintKo: 칸을 다 채우면 `front`와 `rear`가 어디를 가리키는지 보세요.
  rubricKeywords:
  - 다 채우면 가득 참도 front == rear가 되어 빔과 구별 불가
  - '한 칸 비우기: (rear + 1) % N == front면 가득 참, N-1칸만 사용'
  - '원소 수(count)를 따로 둠: N칸 모두 사용, 변수 하나 더 관리'
  - 마지막 연산이 삽입이었는지 플래그로 기록
  modelAnswerKo: '크기 $N$을 모두 채우면 `rear`가 한 바퀴 돌아 `front`와 같은 곳을 가리키므로, `front == rear`만으로는 빈 상태와 가득 찬 상태를 구별할 수 없습니다.


    첫째, 한 칸을 항상 비워 두고 `(rear + 1) % N == front`이면 가득 찬 것으로 봅니다. 추가 변수가 없고 단순하지만 $N-1$개만 담습니다. 둘째, 원소 수를 따로 셉니다. $N$칸을 모두 쓰고 크기 조회도 $O(1)$이지만 삽입·삭제마다 변수를 하나 더 갱신해야 하고, 생산자와 소비자가 다른 스레드면 두 쪽이 같은 변수를 고쳐 동기화가 필요합니다. 셋째, 마지막 연산이 삽입이었는지를 플래그로 두어 `front == rear`일 때 플래그로 가립니다. 칸 낭비는 없지만 조건이 복잡해집니다.'
  maxScore: 10
- id: boost-ds-008-f2
  order: 2
  promptMd: 크기가 고정된 원형 큐가 가득 찼을 때 새 데이터가 들어오면 어떻게 처리하겠습니까? 최근 로그를 보관하는 버퍼와 처리할 작업을 담는 큐를 예로 들어 설명하세요.
  hintKo: 오래된 데이터를 잃어도 되는지가 기준입니다.
  rubricKeywords:
  - 가장 오래된 데이터를 덮어씀(로그·센서처럼 최신이 중요할 때)
  - 거부하거나 생산자를 기다리게 함(작업 큐처럼 잃으면 안 될 때, 역압력)
  - 더 큰 배열로 옮겨 늘림(front부터 순서대로 복사)
  - 정책은 데이터를 잃어도 되는지로 결정
  modelAnswerKo: '기준은 오래된 데이터를 잃어도 되는지입니다. 최근 로그나 센서 값처럼 최신 값이 중요하면 가장 오래된 원소를 덮어씁니다. `front`도 한 칸 옮겨 `rear`가 계속 돌게 하면 되고, 항상 최근 용량만큼(한 칸을 비우는 방식이면 $N-1$개)이 남습니다.


    처리할 작업을 담는 큐는 작업을 잃으면 안 되므로 새 작업을 거부해 오류를 돌려주거나, 생산자가 자리가 날 때까지 기다리게 합니다(역압력). 이렇게 하면 소비자가 느릴 때 생산 속도도 같이 줄어 메모리가 터지지 않습니다. 크기를 키워도 된다면 더 큰 배열을 만들어 `front`부터 순서대로 복사하고 `front = 0`으로 다시 놓습니다. 배열 그대로 복사하면 감긴 순서가 깨지므로 주의해야 합니다.'
  maxScore: 10
- id: boost-ds-008-f3
  order: 3
  promptMd: 원형 큐의 용량을 2의 거듭제곱으로 잡으면 어떤 이점이 있나요? 인덱스를 나머지 연산으로 되돌리지 않고 계속 증가시키는 구현도 설명하세요.
  hintKo: $N = 2^k$이면 `i % N`을 비트 연산으로 바꿀 수 있습니다. 원소 수를 두 인덱스의 차로 구해 보세요.
  rubricKeywords:
  - N = 2^k면 i % N을 i & (N - 1)로 계산해 빠름
  - head와 tail을 계속 증가시키고 원소 수는 tail - head
  - 가득 참은 tail - head == N, 빔은 tail == head로 칸 낭비 없음
  - 부호 없는 정수가 넘쳐도 차 tail - head는 그대로 맞음
  - N이 2의 거듭제곱이라야 넘친 뒤에도 i & (N - 1) 위치가 이어짐
  modelAnswerKo: '용량 $N$이 $2^k$이면 `i % N`을 `i & (N - 1)`로 계산할 수 있어 나눗셈보다 빠릅니다.


    또 `head`와 `tail`을 0으로 돌리지 않고 계속 증가시키는 구현을 쓸 수 있습니다. 원소 수는 `tail - head`이고, 비었으면 `tail == head`, 가득 찼으면 `tail - head == N`이라 칸을 비울 필요가 없습니다. 실제 배열 위치는 `i & (N - 1)`로 구합니다. C처럼 고정 폭 부호 없는 정수를 쓰면 언젠가 값이 넘쳐 0으로 돌아갑니다. 부호 없는 뺄셈은 나머지 연산이라 차 `tail - head`는 넘친 뒤에도 맞고, $N$이 2의 거듭제곱이면 정수 범위가 $N$의 배수라 `i & (N - 1)` 위치도 넘치기 전과 이어집니다. 부호 있는 정수의 넘침은 C에서 정의되지 않은 동작이므로 쓰지 않습니다. 리눅스 커널의 kfifo가 이 방식입니다.'
  maxScore: 10
---

## 문제

원형 큐(circular queue)는 일반 배열 큐의 어떤 문제를 해결하나요? 비어 있는 상태와 가득 찬 상태를 어떻게 구분하는지 설명하세요.

## 해설

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/7-data-structure/circular-queue.png)

크기가 N 인 queue 에서 모든 원소를 다 채우면 rear 는 N-1 을 가리킨다. 이 때, pop 으로 제일 처음 원소를 제거하면 queue 에 남은 공간 1개가 생긴다. 하지만 rear 는 마지막을 가리키고 있기 때문에 더이상 원소를 추가할 수 없다. 이 문제를 해결하기 위해 원형 형태의 `circular queue` 를 사용한다. queue 와 같이 FIFO 구조의 자료형이다.

동작 방식은 다음과 같다.

- 처음에는 front 와 rear 가 같은 메모리를 가리킨다.
- 데이터를 입력하기 위해 rear 는 메모리가 꽉찼는지 검사한다. 꽉찬 경우는 rear 다음 번의 메모리가 front 를 가리키는 경우 ((rear + 1) % N == front) 인데, 꽉차지 않았다면 데이터를 입력하고 rear 는 다음 메모리로 이동한다.
- 데이터를 반환하기 위해 front 는 메모리가 비었는지 검사한다. 빈 경우에는 현재 front 위치와 rear 위치가 같은 경우 (rear == front) 인데, 비지 않았다면 데이터를 반환하고 front 는 다음 메모리로 이동한다.

**References**
- [[자료구조] 큐(QUEUE)와 원형큐(CIRCULAR QUEUE) 개념과 구현 - reakwon](https://reakwon.tistory.com/30)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **인덱스는 나머지 연산으로 돌린다**: `rear`와 `front`를 한 칸 옮길 때 `(i + 1) % N`을 쓰므로 배열 끝에서 처음으로 돌아간다. 삽입·삭제 모두 $O(1)$이다.
- **한 칸을 비워 두는 이유**: 크기 $N$을 다 채우면 가득 찬 상태도 `front == rear`가 되어 빈 상태와 구별할 수 없다. 그래서 위 방식은 $N-1$개까지만 넣는다. 원소 수를 따로 세거나 마지막 연산이 삽입이었는지 기록하면 $N$칸을 모두 쓸 수 있다.
- **쓰임**: 크기가 고정된 버퍼(오디오·네트워크 패킷의 링 버퍼, 키보드 입력 버퍼), 최근 $N$개의 로그 보관.

```python
class CircularQueue:
    def __init__(self, capacity):
        self.buf = [None] * (capacity + 1)  # 한 칸을 비워 가득 참과 빔을 구별한다
        self.front = self.rear = 0

    def is_empty(self):
        return self.front == self.rear

    def is_full(self):
        return (self.rear + 1) % len(self.buf) == self.front

    def push(self, x):
        if self.is_full():
            raise OverflowError("queue is full")
        self.buf[self.rear] = x
        self.rear = (self.rear + 1) % len(self.buf)

    def pop(self):
        if self.is_empty():
            raise IndexError("queue is empty")
        x, self.buf[self.front] = self.buf[self.front], None
        self.front = (self.front + 1) % len(self.buf)
        return x
```

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「circular queue」_
