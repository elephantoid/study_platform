---
id: boost-dist-006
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
followUps:
- id: boost-dist-006-f1
  order: 1
  promptMd: 모분산을 알 때와 모를 때 모평균의 신뢰구간에 각각 어떤 분포를 쓰나요? 모를 때 t 분포를 쓰는 이유는 무엇인가요?
  hintKo: σ 자리에 표본 표준편차 S를 넣으면 분모도 확률변수가 됩니다.
  rubricKeywords:
  - 모분산을 알면 (X̄ - μ)/(σ/√n) ~ N(0, 1)
  - 모르면 S로 대신해 (X̄ - μ)/(S/√n) ~ t(n-1)
  - S의 불확실성만큼 꼬리가 두꺼워 구간이 넓어짐
  - 정규 모집단 가정(크면 중심극한정리로 근사)
  - n이 크면 t와 z의 차이가 작아짐
  modelAnswerKo: '모분산을 알면 $(\bar X - \mu)/(\sigma/\sqrt{n})$이 표준 정규 분포를 따르므로 $\bar X \pm z_{0.025}\,\sigma/\sqrt{n}$으로 구간을 만듭니다. 모를 때는 $\sigma$ 대신 표본 표준편차 $S$를 넣는데, 그러면 분모 $S$도 표본마다 달라지는 확률변수입니다. 정규 모집단에서 이 통계량은 자유도 $n-1$인 t 분포를 따르고, $S$의 불확실성만큼 꼬리가 두꺼워 같은 95%라도 $t_{0.025}(n-1)$이 1.96보다 커서 구간이 넓어집니다.


    모집단이 정규가 아니어도 $n$이 크면 중심극한정리로 근사가 맞고, 이때 t 분포와 표준 정규 분포의 차이도 작아집니다.'
  maxScore: 10
- id: boost-dist-006-f2
  order: 2
  promptMd: t 분포를 표준 정규 변수와 카이제곱 변수로 정의하고, 자유도가 1일 때와 무한대로 갈 때 각각 어떤 분포가 되는지 설명하세요.
  hintKo: 카이제곱 변수를 자유도로 나눈 V/n이 n이 커질 때 어디로 가는지 생각해 보세요.
  rubricKeywords:
  - T = Z / sqrt(V/n), Z ~ N(0,1), V ~ χ²(n), 서로 독립
  - 자유도 1이면 코시 분포(평균·분산 없음)
  - n → ∞이면 V/n → 1이라 N(0,1)로 수렴
  - 분산은 n > 2에서만 n/(n-2)
  modelAnswerKo: '$Z \sim N(0, 1)$과 $V \sim \chi^2(n)$이 독립일 때 $T = Z/\sqrt{V/n}$이 자유도 $n$인 t 분포를 따릅니다.


    자유도가 1이면 코시 분포가 되어 꼬리가 매우 두껍고 평균과 분산이 정의되지 않습니다. 평균은 $n > 1$에서 0, 분산은 $n > 2$에서 $n/(n-2)$로만 존재합니다. $n$이 커지면 $V/n$은 큰 수의 법칙으로 $E[Z_i^2] = 1$로 수렴하므로 $T$는 $Z$, 즉 표준 정규 분포로 수렴합니다.'
  maxScore: 10
- id: boost-dist-006-f3
  order: 3
  promptMd: 표본 평균의 t 통계량에서 자유도가 $n$이 아니라 $n-1$인 이유를 표본 분산의 관점에서 설명하세요.
  hintKo: 표본 평균에서 잰 편차들의 합이 항상 얼마인지 보세요.
  rubricKeywords:
  - 편차 X_i - X̄의 합은 항상 0이라 독립적으로 움직이는 것은 n-1개
  - 그래서 S^2은 n-1로 나눠야 불편추정량
  - (n-1)S^2/σ^2 ~ χ²(n-1)
  - 정규 모집단에서 X̄와 S^2가 독립이라 t(n-1)
  modelAnswerKo: '표본 분산은 표본 평균 $\bar X$에서 잰 편차 $X_i - \bar X$로 계산하는데, 이 편차들은 합이 항상 0이라는 제약이 있어 $n$개 중 $n-1$개만 자유롭게 움직입니다. 그래서 $S^2 = \frac{1}{n-1}\sum (X_i - \bar X)^2$로 나눠야 $\sigma^2$의 불편추정량이 되고, 정규 모집단에서는 $(n-1)S^2/\sigma^2 \sim \chi^2(n-1)$입니다.


    정규 모집단에서는 $\bar X$와 $S^2$가 독립이므로, t 분포의 정의에 $Z = (\bar X - \mu)/(\sigma/\sqrt{n})$과 $V = (n-1)S^2/\sigma^2$을 넣으면 $(\bar X - \mu)/(S/\sqrt{n}) \sim t(n-1)$이 됩니다.'
  maxScore: 10
---

## 문제

t 분포는 무엇이고 표준 정규 분포와 어떻게 다른가요? 자유도가 커지면 어떻게 되나요?

## 해설

t 분포는 정규분포와 같이 중심을 기준으로 좌우 대칭이고 종모양 형태를 갖고 중심은 0으로 고정되어 있는 분포이다.

자유도(degree of freedom, df)에 따라 종의 형태가 조금씩 변화한다.

df는 표본수와 관련이 있는 개념으로, 표본이 많아지면 표준정규분포와 거의 동일한 형태를 보인다.

$Y \sim t(n)$이면,

$$
f(y) = \frac{\Gamma\left(\frac{n+1}{2}\right)}{\Gamma\left(\frac{n}{2}\right)\cdot\sqrt{\pi n}}\cdot\left(\frac{n}{y^2+n}\right)^{\frac{n+1}{2}},\quad-\infty < y < \infty
$$

$$
E[Y] = 0 \ (n > 1) \quad \operatorname{Var}[Y] = \frac{n}{n-2} \ (n > 2)
$$

> 감마 함수

$$
\Gamma(x) = \int_{0}^{\infty}u^{x-1}e^{-u}du
$$

**References**
- [8.5 스튜던트 t분포, 카이제곱분포, F분포 - 데이터 사이언스 스쿨](https://datascienceschool.net/02%20mathematics/08.05%20%EC%8A%A4%ED%8A%9C%EB%8D%98%ED%8A%B8%20t%EB%B6%84%ED%8F%AC,%20%EC%B9%B4%EC%9D%B4%EC%A0%9C%EA%B3%B1%EB%B6%84%ED%8F%AC,%20F%EB%B6%84%ED%8F%AC.html)
- [2.4 t-분포(t-distribution, Student's t-distribution) - Must Learning with R](https://wikidocs.net/34009)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **정의**: $Z \sim N(0, 1)$과 $V \sim \chi^2(n)$이 독립일 때 $T = Z / \sqrt{V/n} \sim t(n)$이다.
- **쓰임**: 정규 모집단에서 모분산을 모를 때 표본 표준편차 $S$로 표준화한 $(\bar X - \mu)/(S/\sqrt{n})$은 $t(n-1)$을 따른다. 그래서 평균의 신뢰구간과 t 검정에 쓴다.
- **꼬리**: 정규 분포보다 꼬리가 두꺼워 같은 신뢰수준의 구간이 더 넓다. $n = 1$이면 평균도 없는 코시 분포이고, $n \to \infty$이면 표준 정규 분포가 된다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「t 분포」_
