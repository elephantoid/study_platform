---
id: boost-dist-002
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
- id: boost-dist-002-f1
  order: 1
  promptMd: 이항 분포의 기댓값 $N\theta$와 분산 $N\theta(1-\theta)$를 베르누이 분포에서 유도하세요.
  hintKo: 이항 확률변수를 베르누이 확률변수 N개의 합으로 써 보세요.
  rubricKeywords:
  - X = X_1 + ... + X_N, X_i는 독립인 Bern(θ)
  - 기댓값의 선형성으로 E[X] = Nθ (독립 불필요)
  - 베르누이 분산 E[X_i^2] - θ^2 = θ(1-θ)
  - 독립이라 분산이 더해져 Nθ(1-θ)
  modelAnswerKo: '$N$번의 시행 중 성공 횟수 $X$는 $i$번째 시행이 성공하면 1인 $X_i$들의 합 $X = X_1 + \dots + X_N$이고, $X_i$는 서로 독립인 $\operatorname{Bern}(\theta)$입니다. 기댓값은 선형성으로 $E[X] = \sum E[X_i] = N\theta$입니다. 이 단계에는 독립이 필요 없습니다.


    베르누이 변수는 $X_i^2 = X_i$이므로 $\operatorname{Var}[X_i] = E[X_i^2] - E[X_i]^2 = \theta - \theta^2 = \theta(1 - \theta)$입니다. $X_i$들이 독립이라 공분산이 0이고 분산이 그대로 더해지므로 $\operatorname{Var}[X] = N\theta(1 - \theta)$입니다.'
  maxScore: 10
- id: boost-dist-002-f2
  order: 2
  promptMd: $N$이 크고 $\theta$가 아주 작을 때와, $N$이 크고 $\theta$가 0이나 1에 치우치지 않을 때 이항 분포를 각각 어떤 분포로 근사하나요? 근사할 때 주의할 점도 말해 보세요.
  hintKo: Nθ가 일정하게 유지되며 N이 커지는 경우와, 중심극한정리를 떠올려 보세요.
  rubricKeywords:
  - θ가 작고 Nθ = λ가 적당하면 포아송(λ) 근사
  - Nθ와 N(1-θ)가 충분히 크면 정규 N(Nθ, Nθ(1-θ)) 근사(중심극한정리)
  - 이산을 연속으로 근사하므로 연속성 보정(±0.5)
  - θ가 0이나 1에 가까워 Nθ나 N(1-θ)가 작으면 비대칭이라 정규 근사가 나쁨
  modelAnswerKo: '$N$이 크고 $\theta$가 작아 $N\theta = \lambda$가 적당한 크기로 유지되면 이항 분포는 포아송 분포 $\operatorname{Poisson}(\lambda)$에 가까워집니다. 드물게 일어나는 사건의 횟수, 예를 들어 하루 동안의 결함 수 같은 경우입니다.


    $N\theta$와 $N(1 - \theta)$가 모두 충분히 크면(흔히 각각 10 이상) 이항 분포는 독립 베르누이의 합이므로 중심극한정리로 정규 분포 $N(N\theta, N\theta(1 - \theta))$에 가까워집니다. 이산 분포를 연속 분포로 근사하므로 $P(X \le k)$는 $k + 0.5$까지 적분하는 연속성 보정을 하면 더 정확합니다. $\theta$가 0이나 1에 가까워 $N\theta$나 $N(1 - \theta)$가 작으면 분포가 한쪽으로 치우쳐 정규 근사가 나쁩니다. 이때 $N$을 충분히 키우면 다시 좋아집니다.'
  maxScore: 10
- id: boost-dist-002-f3
  order: 3
  promptMd: A/B 테스트에서 사용자 $N$명 중 $s$명이 전환했습니다. 전환율 $\theta$의 최대우도 추정값과 그 표준오차를 구하고, 95% 신뢰구간은 어떻게 만드는지 설명하세요.
  hintKo: 이항 분포의 로그우도를 θ로 미분해 보세요. 추정값의 분산은 이항 분포의 분산에서 나옵니다.
  rubricKeywords:
  - 최대우도 추정값 θ̂ = s / N
  - Var(θ̂) = θ(1-θ)/N, 표준오차 sqrt(θ̂(1-θ̂)/N)
  - 95% 구간 θ̂ ± 1.96 × 표준오차(N이 클 때)
  - N이 작거나 θ̂가 0·1에 가까우면 Wilson 구간 등
  modelAnswerKo: '로그우도는 $s \log\theta + (N - s)\log(1 - \theta)$에 상수를 더한 것이고, 미분해 0으로 놓으면 $s/\theta = (N - s)/(1 - \theta)$에서 $\hat\theta = s/N$, 즉 관측된 전환 비율입니다. $\operatorname{Var}[s] = N\theta(1 - \theta)$이므로 $\operatorname{Var}[\hat\theta] = \theta(1 - \theta)/N$이고, 표준오차는 $\theta$ 자리에 $\hat\theta$를 넣은 $\sqrt{\hat\theta(1 - \hat\theta)/N}$입니다.


    $N$이 충분히 크면 정규 근사로 95% 신뢰구간을 $\hat\theta \pm 1.96 \times$ 표준오차로 만듭니다(Wald 구간). $N$이 작거나 $\hat\theta$가 0이나 1에 가까우면 이 구간이 0과 1을 넘거나 너무 좁아지므로 Wilson 구간 같은 대안을 씁니다.'
  maxScore: 10
---

## 문제

이항 분포는 무엇이고 베르누이 분포와 어떤 관계인가요? 확률질량함수와 기댓값·분산을 설명하세요.

## 해설

베르누이 시행을 $N$번 시행한 것을 말한다. 예를 들어, 동전 던지기를 10번 던져서 앞면이 나온 횟수를 확률 변수로 둔다. 마찬가지로 시행 결과가 횟수로 나오므로 이산확률변수이다.

- `pmf` : $\operatorname{Bin}(x;N, \theta) = \binom{N}{x} \theta^x (1-\theta)^{N-x}$
- `expectation` : $E[X] = N\theta$
- `variance` : $\operatorname{Var}[X] = N\theta ( 1-\theta)$

**References**
- [확률분포 : 베르누이분포, 이항분포, 카테고리분포, 다항분포 - Fall in Machine-Learning](https://imjuno.tistory.com/entry/basicdistribution)
- [8.2 베르누이분포와 이항분포 - 데이터 사이언스 스쿨](https://datascienceschool.net/02%20mathematics/08.02%20%EB%B2%A0%EB%A5%B4%EB%88%84%EC%9D%B4%EB%B6%84%ED%8F%AC%EC%99%80%20%EC%9D%B4%ED%95%AD%EB%B6%84%ED%8F%AC.html)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **기댓값과 분산의 근거**: $X = X_1 + \dots + X_N$이고 $X_i$는 서로 독립인 $\operatorname{Bern}(\theta)$이다. 기댓값은 선형성으로 $N\theta$, 분산은 독립이라 더해져 $N\theta(1 - \theta)$이다.
- **근사**: $N$이 크고 $N\theta$와 $N(1 - \theta)$가 충분히 크면(흔히 각각 10 이상) 정규 분포 $N(N\theta, N\theta(1 - \theta))$로, $N$이 크고 $\theta$가 작아 $N\theta = \lambda$가 적당하면 포아송 분포 $\operatorname{Poisson}(\lambda)$로 근사한다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「이항 분포」_
