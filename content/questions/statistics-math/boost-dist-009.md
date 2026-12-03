---
id: boost-dist-009
topicId: statistics-math
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- rs
- ds
reviewTarget:
  noteId: boost-dist-index
status: draft
generation:
  by: claude-code
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-02'
---

## 문제

감마 분포는 무엇을 나타내는 분포이고 확률밀도함수는 어떻게 되나요? 감마 함수와 팩토리얼의 관계도 설명하세요.

## 해설

감마 분포는 **감마 함수**를 사용하여 전체 **k번의 사건**이 일어날 때까지 **걸리는 시간**을 나타내는 연속 확률분포이다.

$\theta$와 $k$는 감마 분포의 모수이다.

감마 분포는 $0 \sim \infty$까지 값을 가질 수 있으며 모수의 베이지안 추정을 위해 사용된다.

$$
f(x, k, \theta) = x^{k-1}\frac{e^{-x / \theta}}{\theta^k \Gamma (k)} \quad \text{for x > 0}
$$

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/1-statistics-math/gamma-distribution.png)

**감마 함수**  
**팩토리얼**을 함수로 일반화한 것

$$
\Gamma (z) = \int_0^\infty t^{z-1} e^{-t} dt \ (\Re \ z > 0)
$$

$$
\Gamma (n) = (n - 1)!
$$

**References**
- [갈아먹는 통계 기초 [1] 확률 분포 정리 - 갈아먹는 머신러닝](https://yeomko.tistory.com/33)
- [8.7 베타분포, 감마분포, 디리클레분포 - datascience school](https://datascienceschool.net/02%20mathematics/08.07%20%EB%B2%A0%ED%83%80%EB%B6%84%ED%8F%AC,%20%EA%B0%90%EB%A7%88%EB%B6%84%ED%8F%AC,%20%EB%94%94%EB%A6%AC%ED%81%B4%EB%A0%88%20%EB%B6%84%ED%8F%AC.html)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **기댓값과 분산**: $E[X] = k\theta$, $\operatorname{Var}[X] = k\theta^2$이다.
- **다른 분포와의 관계**: $k = 1$이면 지수 분포다. $k$가 정수이면 평균이 $\theta$인 서로 독립인 지수 분포 변수 $k$개의 합(얼랑 분포)이라, 사건이 평균 $\theta$ 간격으로 일어나는 포아송 과정에서 $k$번째 사건까지 걸리는 시간이 된다. 카이제곱 분포는 $\chi^2(n) = \operatorname{Gamma}(k = n/2, \theta = 2)$이다.
- **베이지안 추정**: 포아송 분포의 비율 $\lambda$에 대한 켤레 사전분포라, 사전분포를 감마로 두면 사후분포도 감마가 된다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「감마 분포」_
