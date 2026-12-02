---
id: boost-algo-001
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
- id: boost-algo-001-f1
  order: 1
  promptMd: '"빅오는 최악의 경우, 오메가는 최선의 경우, 세타는 평균의 경우"라는 설명은 맞나요? 삽입 정렬을 예로 들어 설명하세요.'
  hintKo: 표기법은 함수의 상한·하한이고, 최선·최악은 어떤 입력을 보느냐입니다. 두 축을 따로 생각해 보세요.
  rubricKeywords:
  - '틀림: 표기법(상한·하한)과 경우(최선·평균·최악)는 다른 축'
  - O는 상한, Ω는 하한, Θ는 둘 다
  - 삽입 정렬 최악 Θ(N^2), 최선 Θ(N)
  - 전체 실행 시간은 O(N^2)이고 Ω(N)이지만 Θ(N^2)는 아님
  modelAnswerKo: '틀린 설명입니다. $O$, $\Omega$, $\Theta$는 어떤 함수의 상한, 하한, 둘 다를 나타내는 표기이고, 최선·평균·최악은 어떤 입력에서의 실행 시간을 볼지를 정하는 것입니다. 두 축은 독립이라 "최악의 경우 $\Omega(N^2)$"나 "최선의 경우 $O(N)$"처럼 섞어 쓸 수 있습니다.


    삽입 정렬의 최악(역순 입력)은 $\Theta(N^2)$이고, 그래서 $O(N^2)$이면서 $\Omega(N^2)$입니다. 최선(정렬된 입력)은 $\Theta(N)$입니다. 입력을 정하지 않은 전체 실행 시간에 대해서는 "$O(N^2)$이다"와 "$\Omega(N)$이다"는 참이지만, 최선이 $N$이므로 "$\Theta(N^2)$이다"는 거짓입니다.'
  maxScore: 10
- id: boost-algo-001-f2
  order: 2
  promptMd: '동적 배열(파이썬 list)의 `append`는 가끔 전체를 복사하는데도 $O(1)$이라고 합니다. 어떤 뜻의 $O(1)$이고 왜 그런가요? 용량을 2배가 아니라 일정한 칸 수(예: 10칸)씩 늘리면 어떻게 되나요?'
  hintKo: 원소 $N$개를 넣는 동안 복사가 모두 몇 번 일어나는지 더해 보세요.
  rubricKeywords:
  - 분할 상환(amortized) O(1)이지 한 번의 최악은 O(N)
  - 2배씩 늘리면 총 복사 N + N/2 + ... < 2N
  - 일정한 칸 수씩 늘리면 총 복사 Θ(N^2/k), 분할 상환 O(N)
  - '비율만 일정하면(예: 1.125배) 분할 상환 O(1)'
  modelAnswerKo: '분할 상환(amortized) $O(1)$입니다. 용량이 찼을 때의 `append` 한 번은 전체를 새 배열로 복사하므로 $O(N)$이지만, $N$번의 `append`를 합친 비용을 $N$으로 나누면 상수입니다. 용량을 2배씩 늘리면 복사는 용량이 $1, 2, 4, \dots$일 때만 일어나고 총 복사 횟수가 $N + N/2 + N/4 + \dots < 2N$이라 원소당 $O(1)$입니다.


    일정한 $k$칸씩 늘리면 $k, 2k, 3k, \dots$마다 복사가 일어나 총 복사가 약 $N^2/(2k)$이고, 원소당 $O(N)$이 됩니다. 늘리는 비율이 일정하기만 하면 2배가 아니어도 됩니다. CPython의 list는 약 1.125배씩 늘리는데, 그래도 등비급수라 분할 상환 $O(1)$입니다.'
  maxScore: 10
- id: boost-algo-001-f3
  order: 3
  promptMd: 재귀로 구현한 이진 탐색과 반복문으로 구현한 이진 탐색의 시간·공간 복잡도를 비교하세요. 공간 복잡도에는 무엇을 포함해야 하나요?
  hintKo: 재귀 호출 하나가 스택에 무엇을 남기는지, 호출이 몇 단계까지 쌓이는지 생각해 보세요.
  rubricKeywords:
  - 둘 다 시간 O(log N)
  - 재귀는 호출 스택 깊이 O(log N)만큼 공간
  - 반복문은 보조 공간 O(1)
  - 공간 복잡도에는 재귀 스택을 포함하고, 입력을 포함하는지 밝혀야 함
  - 파이썬은 꼬리 재귀 최적화가 없음
  modelAnswerKo: '둘 다 탐색 구간을 절반씩 줄이므로 시간은 $O(\log N)$입니다. 공간은 다릅니다. 재귀 구현은 호출마다 스택 프레임이 쌓이고 깊이가 $O(\log N)$이라 공간도 $O(\log N)$입니다. 파이썬은 꼬리 재귀를 최적화하지 않으므로 꼬리 호출 형태로 써도 마찬가지입니다. 반복문 구현은 인덱스 몇 개만 쓰므로 보조 공간이 $O(1)$입니다.


    공간 복잡도에는 명시적으로 만든 자료구조뿐 아니라 재귀 호출 스택도 포함해야 합니다. 또 입력 자체를 셀지 말지에 따라 값이 달라지므로, 보통은 입력을 뺀 보조 공간이라고 밝히고 말합니다.'
  maxScore: 10
---

## 문제

시간 복잡도와 공간 복잡도는 무엇이고, 빅오(O)·오메가(Ω)·세타(Θ) 표기는 각각 무엇을 뜻하나요?

## 해설

복잡도란 알고리즘의 성능을 평가하는 척도로 <strong>시간 복잡도(Time Complexity)</strong>와 <strong>공간 복잡도(Space Complexity)</strong>로 나뉜다.

- 시간 복잡도(Time Complexity): 알고리즘에 사용되는 연산 횟수의 총량
- 공간 복잡도(Space Complexity): 알고리즘에 사용되는 메모리 공간의 총량

즉, 시간 복잡도는 속도에 대한 분석 결과이고, 공간 복잡도는 메모리 사용량에 대한 분석 결과이다.

알고리즘의 복잡도는 점근적 표기법으로 나타내는데, 점근적 표기법에는 대표적으로 O(빅오), Ω(오메가), Θ(세타)가 있다.

- O Notation (빅오 표기법): 점근적 상한선
- Ω Notation (오메가 표기법): 점근적 하한선
- Θ Notation (세타 표기법): 점근적 상한선이면서 하한선(차수가 정확히 같음)

일반적으로 최악의 경우의 성능을 빅오 표기법으로 나타내는 일이 많다. 다만 표기법(상한·하한)과 최선·평균·최악(어떤 입력을 보는지)은 서로 다른 축이다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/8-algorithm/complexity.png)

**References**
- [알고리즘의 시간 복잡도와 Big-O 쉽게 이해하기 - Chulgil.Lee](https://blog.chulgil.me/algorithm/)
- [시간복잡도와 공간복잡도(Time Complexity Space Complexity) - 오늘도 MadPlay!](https://madplay.github.io/post/time-complexity-space-complexity)
- [[컴퓨터 알고리즘 성능분석] 점근적 표기법 (Asymptotic Notation) - 될성부른떡잎](https://ledgku.tistory.com/31)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **표기와 경우는 다른 축이다**: $f(N) = O(g(N))$은 어떤 상수 $c > 0$, $N_0$가 있어 $N \ge N_0$에서 $f(N) \le c \cdot g(N)$이라는 뜻이다. $\Omega$는 같은 식의 하한, $\Theta$는 둘 다다. 최선·평균·최악은 어떤 입력에서의 실행 시간을 보느냐이고, 각각에 $O$·$\Omega$·$\Theta$를 모두 쓸 수 있다. 예를 들어 삽입 정렬은 최악 $\Theta(N^2)$, 최선 $\Theta(N)$이다.
- **공간 복잡도**: 보통 입력을 뺀 보조 공간을 말하며, 재귀 호출 스택도 포함한다.
- **분할 상환(amortized)**: 가끔 비싼 연산이 있어도 연산 $M$번의 총비용을 $M$으로 나눈 값이다. 동적 배열의 `append`가 분할 상환 $O(1)$인 것이 대표 예다. 확률적 평균과 달리 최악의 입력에서도 성립한다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「시간, 공간 복잡도」_
