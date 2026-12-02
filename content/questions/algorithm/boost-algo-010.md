---
id: boost-algo-010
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
- id: boost-algo-010-f1
  order: 1
  promptMd: 분할 정복과 동적 프로그래밍은 둘 다 문제를 작은 문제로 나눕니다. 무엇이 다르고, 위의 피보나치 코드는 어느 쪽으로 풀어야 하나요?
  hintKo: 나눈 하위 문제들이 서로 겹치는지 보세요. `fibb(5)`의 호출 트리를 그려 보면 됩니다.
  rubricKeywords:
  - '분할 정복: 하위 문제가 서로 독립(겹치지 않음)'
  - 'DP: 하위 문제가 겹쳐 결과를 저장해 재사용'
  - 단순 재귀 피보나치는 지수 시간
  - DP로 O(N) 시간(값 두 개만 두면 O(1) 공간)
  modelAnswerKo: '분할 정복은 나눈 하위 문제들이 서로 겹치지 않아 각각 한 번씩만 풉니다. 합병 정렬의 왼쪽 절반과 오른쪽 절반이 그 예입니다. 동적 프로그래밍은 같은 하위 문제가 여러 번 나타날 때 그 답을 저장해 다시 쓰는 방법입니다.


    피보나치는 `fibb(n-1)`도 `fibb(n-2)`를 다시 부르므로 하위 문제가 크게 겹치고, 위 코드는 같은 값을 반복 계산해 지수 시간이 걸립니다. 그래서 동적 프로그래밍으로 풀어야 합니다. 메모이제이션이나 아래에서부터 채우는 반복문으로 $O(N)$ 시간에 풀고, 직전 두 값만 두면 공간도 $O(1)$입니다.'
  maxScore: 10
- id: boost-algo-010-f2
  order: 2
  promptMd: 분할 정복 알고리즘의 시간 복잡도를 점화식으로 세우고 마스터 정리로 풀어 보세요. 합병 정렬, 이진 탐색, 그리고 크기 $N/2$인 곱셈 3번으로 큰 수를 곱하는 카라추바 곱셈에 적용하세요.
  hintKo: $T(N) = aT(N/b) + f(N)$에서 $N^{\log_b a}$와 $f(N)$의 차수를 비교합니다.
  rubricKeywords:
  - T(N) = aT(N/b) + f(N), 기준은 N^(log_b a)
  - '합병 정렬: a=2, b=2, f=N → Θ(N log N)'
  - '이진 탐색: a=1, b=2, f=1 → Θ(log N)'
  - '카라추바: a=3, b=2, f=N → Θ(N^(log_2 3)) ≈ N^1.585'
  modelAnswerKo: '크기 $N$인 문제를 크기 $N/b$인 하위 문제 $a$개로 나누고 나누기·합치기에 $f(N)$이 들면 $T(N) = aT(N/b) + f(N)$입니다. 마스터 정리는 $f(N)$을 $N^{\log_b a}$와 비교합니다. $f$가 다항식만큼 작으면 $\Theta(N^{\log_b a})$, 같은 차수면 $\Theta(N^{\log_b a} \log N)$, 다항식만큼 크고 정칙 조건을 만족하면 $\Theta(f(N))$입니다.


    합병 정렬은 $a = 2$, $b = 2$, $f(N) = \Theta(N)$이고 $N^{\log_2 2} = N$과 같은 차수라 $\Theta(N \log N)$입니다. 이진 탐색은 $a = 1$, $b = 2$, $f = \Theta(1)$이고 $N^0 = 1$과 같은 차수라 $\Theta(\log N)$입니다. 카라추바는 $a = 3$, $b = 2$, $f = \Theta(N)$이고 $N^{\log_2 3} \approx N^{1.585}$가 더 크므로 $\Theta(N^{\log_2 3})$이라, 단순 곱셈의 $\Theta(N^2)$보다 빠릅니다.'
  maxScore: 10
- id: boost-algo-010-f3
  order: 3
  promptMd: $a^n$을 $n$번 곱하는 대신 분할 정복으로 계산하는 방법과 곱셈 횟수를 설명하세요. 같은 방법을 피보나치 수에 쓰려면 어떻게 하나요?
  hintKo: $n$이 짝수일 때와 홀수일 때 $a^n$을 $a^{\lfloor n/2 \rfloor}$로 나타내 보세요. 피보나치는 2×2 행렬의 거듭제곱으로 쓸 수 있습니다.
  rubricKeywords:
  - a^n = (a^(n/2))^2, 홀수면 a를 한 번 더 곱함
  - 곱셈 O(log n)번
  - '[[1,1],[1,0]]^n의 원소가 피보나치 수'
  - 행렬 곱셈 O(log n)번으로 F(n) (큰 수면 나머지 연산을 곁들임)
  modelAnswerKo: '$n$이 짝수면 $a^n = (a^{n/2})^2$, 홀수면 $a^n = a \cdot (a^{\lfloor n/2 \rfloor})^2$로 계산합니다. 크기 $n/2$인 하위 문제 하나를 풀고 곱셈을 한두 번 하므로 $T(n) = T(n/2) + O(1)$이고 곱셈은 $O(\log n)$번입니다. 반복문으로 $n$의 비트를 하나씩 보며 계산해도 같습니다.


    피보나치는 $\begin{pmatrix}1 & 1 \\ 1 & 0\end{pmatrix}^n = \begin{pmatrix}F(n+1) & F(n) \\ F(n) & F(n-1)\end{pmatrix}$이므로, 이 2×2 행렬을 같은 방법으로 거듭제곱하면 행렬 곱셈 $O(\log n)$번으로 $F(n)$을 얻습니다. 수가 아주 커지므로 실제로는 큰 소수로 나눈 나머지를 구하는 문제에서 많이 쓰고, 나머지를 쓰지 않으면 자릿수가 커지는 큰 수 곱셈 비용까지 따져야 합니다.'
  maxScore: 10
---

## 문제

분할 정복은 무엇이고 동적 프로그래밍과 어떻게 다른가요? 분할 정복 알고리즘의 시간 복잡도는 어떻게 구하나요?

## 해설

분할 정복(Divide and Conquer)은 문제를 **분할**해서 분할한 문제를 **해결**한 다음 결과를 **조합**하는 알고리즘이다. 큰 문제를 작은 문제로 분할한다는 관점에서 하향식 접근 방법으로 문제를 푼다고 볼 수 있다.

- **분할**: 문제를 동일한 유형의 여러 하위 문제로 나누는 것
- **해결**: 가장 작은 단위의 하위 문제를 해결하는 것
- **조합**: 하위 문제에 대한 결과를 원래 문제에 대한 결과로 조합하는 것

분할 정복 알고리즘은 보통 재귀를 사용하여 구현한다. 다음은 피보나치 수열을 분할 정복 형태(재귀)로 쓴 코드이다. 다만 하위 문제가 겹쳐 좋은 예는 아니다(아래 보강 참고).

```python
def fibb(n):
  if n <= 1:
    return 1
  return fibb(n-1) + fibb(n-2)
```

**References**
- [Divide-and-conquer algorithm - Wikipedia](https://en.wikipedia.org/wiki/Divide-and-conquer_algorithm)
- [22장. 분할 정복 - 파이썬 알고리즘 인터뷰](http://www.yes24.com/Product/Goods/91084402)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **피보나치가 좋은 예가 아닌 이유**: `fibb(n-1)`과 `fibb(n-2)`가 같은 하위 문제를 반복해서 풀어 호출 수가 지수적으로 늘어난다($\Theta(\varphi^N)$, $\varphi \approx 1.618$). 하위 문제가 겹치면 동적 프로그래밍(메모이제이션·타뷸레이션)으로 $O(N)$에 푼다. 분할 정복의 전형은 하위 문제가 서로 겹치지 않는 합병 정렬, 퀵 정렬, 이진 탐색, 거듭제곱이다.
- **시간 복잡도: 점화식과 마스터 정리**: 크기 $N$인 문제를 크기 $N/b$인 하위 문제 $a$개로 나누고 분할·조합에 $f(N)$이 들면 $T(N) = aT(N/b) + f(N)$이다. $f(N)$을 $N^{\log_b a}$와 비교해, $f$가 다항식만큼($N^\epsilon$배) 작으면 $\Theta(N^{\log_b a})$, 같은 차수면 $\Theta(N^{\log_b a} \log N)$, 다항식만큼 크면(정칙 조건 아래) $\Theta(f(N))$이다. $T(N) = 2T(N/2) + N\log N$처럼 그 사이에 끼면 이 세 경우에 해당하지 않는다. 합병 정렬은 $a = b = 2$, $f = N$이라 $\Theta(N \log N)$이다.
- 위 코드는 `fibb(0) = fibb(1) = 1`로 시작하므로 `fibb(n)`은 흔히 쓰는 정의 $F(0) = 0, F(1) = 1$의 $F(n+1)$이다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「Divide and Conquer」_
