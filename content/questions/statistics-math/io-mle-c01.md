---
id: io-mle-c01
topicId: statistics-math
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- ds
- rs
reviewTarget:
  cardId: boost-stat-005
status: draft
generation:
  by: antigravity
  model: gemini-4-neon
  at: '2026-12-10'
review:
  by: claude-code
  model: claude-opus-5-5
  verdict: pass
  at: '2026-12-10'
  reasons:
  - '다른 계열(Anthropic) 교차 검수: 모든 수식·수치를 직접 다시 계산해 확인(사실 오류 없음).'
followUps:
- id: io-mle-c01-f1
  order: 1
  promptMd: 로지스틱 회귀 학습 데이터가 완벽히 선형 분리 가능할 때 MLE 와 가우시안 사전분포 기반 MAP 는 각각 어떻게 행동하며, 왜 그런 차이가 생기나요?
  hintKo: 결정 경계의 마진을 키울수록 시그모이드 확률과 로그우도가 어떻게 변하는지 살펴보세요.
  rubricKeywords:
  - 선형 분리 가능 시 MLE 가중치 노름 무한대 발산
  - 마진을 키워 로그우도를 0에 가깝게 만들려 함
  - 가우시안 사전분포의 L2 벌점이 가중치 증가 억제
  - MAP 목적함수가 강볼록해 유일한 유한 해 존재
  - 과신된 예측 확률과 계수 발산을 정규화로 방지
  modelAnswerKo: '데이터가 완벽히 선형 분리 가능하면, 결정 경계 방향의 가중치 벡터 $w$ 에 양의 상수 $c$ 를 곱해 키울수록 모든 표본의 예측 확률이 0 또는 1에 가까워지고 로그우도는 상한인 0에 수렴합니다. 따라서 MLE 는 유한한 최댓값을 갖지 못하고 $\|w\|_2 \to \infty$ 로 발산하며, 예측 확률이 극단적으로 과신됩니다.


    반면 등방성 가우시안 사전분포를 둔 MAP 는 음의 로그우도에 $\frac{1}{2\tau^2}\|w\|_2^2$ 항이 더해집니다. 이 항 덕분에 목적함수가 강볼록(strictly convex)이 되고, 가중치가 무한히 커지면 벌점이 무한대로 늘어나므로 유일하고 유한한 해가 존재합니다. 결국 MAP 는 소표본이나 고차원 환경에서 발생하는 발산과 과신을 막는 역할을 합니다.'
  maxScore: 10
- id: io-mle-c01-f2
  order: 2
  promptMd: MAP 추정이 사후분포의 대표값으로 부적절해지는 상황은 언제이며, 재매개화 의존성이 실무에서 어떤 문제를 만들 수 있나요?
  hintKo: 고차원 분포에서 밀도가 가장 높은 지점과 확률 질량이 모인 영역의 차이, 그리고 변수 변환 시 야코비안을 떠올려 보세요.
  rubricKeywords:
  - 비대칭·다봉 사후분포에서 최빈값과 평균의 괴리
  - 고차원에서 밀도 피크와 확률 질량 집중 영역 불일치
  - 비선형 변환 시 야코비안 때문에 MAP 해 위치 이동
  - 분산 대 로그분산 등 매개화 선택에 따라 추정치 변동
  - 사후 샘플링이나 예측 분포 적분으로 불확실성 반영
  modelAnswerKo: '사후분포가 크게 치우쳤거나 여러 봉우리를 가지면, 밀도가 가장 높은 최빈값(MAP)은 분포의 중심이나 기대 손실을 최소화하는 값과 멀어집니다. 특히 고차원에서는 밀도가 최대인 지점 주변의 부피가 매우 작아 실제 확률 질량이 몰린 전형 집합(typical set)과 어긋날 수 있습니다.


    또한 MAP 는 변수 변환에 불변이 아닙니다. 예를 들어 분산 $\sigma^2$ 에 대해 MAP 를 구한 값과 표준편차 $\sigma$ 나 로그분산 $\ln \sigma^2$ 로 매개화해 MAP 를 구한 값은 야코비안 항 때문에 서로 다릅니다. 예측 불확실성이 중요한 의사결정에서는 단일 MAP 대신 사후 샘플링(MCMC)이나 변분 추론 등으로 예측 분포를 적분해 쓰는 것이 안전합니다.'
  maxScore: 10
- id: io-mle-c01-f3
  order: 3
  promptMd: 표본 수 $n$ 이 계속 늘어나는 환경에서 평균 손실 $\frac{1}{n}\mathcal{L}_{\mathrm{NLL}}(w) + \lambda_{\mathrm{avg}}\|w\|_2^2$ 를 최소화하고 있습니다. 데이터가 10배 늘 때 베이즈 관점에서 $\lambda_{\mathrm{avg}}$ 를 어떻게 조정해야 하며, 실무에서는 왜 다르게 정하기도 하나요?
  hintKo: 전체 로그우도 합에 붙는 사전분포 항과 평균 손실에 붙는 정규화 항의 스케일 차이를 비교해 보세요.
  rubricKeywords:
  - 고정 사전분포 유지 시 평균 손실의 정규화 계수 1/n 비례
  - 표본 10배 증가 시 이론상 정규화 계수 1/10 축소
  - 데이터 증가와 함께 피처·모델 용량도 커지는 현실
  - 분포 이동·라벨 노이즈 대응 위해 강도 유지 가능
  - 검증 세트 성능과 교차검증으로 최종 계수 결정
  modelAnswerKo: '전체 로그우도 합 기준의 MAP 목적함수는 $\mathcal{L}_{\mathrm{NLL}}(w) + \frac{1}{2\tau^2}\|w\|_2^2$ 입니다. 양변을 표본 수 $n$ 으로 나누면 평균 손실 기준 정규화 계수는 $\lambda_{\mathrm{avg}} = \frac{1}{2n\tau^2}$ 가 됩니다. 사전분산 $\tau^2$ 를 고정한 베이즈 관점이라면 데이터가 10배 늘어날 때 $\lambda_{\mathrm{avg}}$ 를 10분의 1로 줄여야 같은 사전분포를 유지합니다.


    다만 실무에서는 데이터가 늘면서 피처 수나 모델 크기도 함께 키우는 경우가 많고, 공변량 이동이나 라벨 노이즈에 대비해 일정 수준의 정규화를 남기기도 합니다. 따라서 $1/n$ 스케일링을 출발점으로 삼되 최종 $\lambda_{\mathrm{avg}}$ 는 최신 검증 세트나 교차검증 성능으로 다시 선택합니다.'
  maxScore: 10
---

## 문제

최대우도추정(MLE)과 최대사후확률추정(MAP)의 차이를 설명하고, 로지스틱 회귀의 L2 정규화가 어떤 사전분포의 MAP 인지 유도하세요. 데이터가 많아질 때 둘의 관계도 설명하세요.

## 해설

관측 데이터 $\mathcal{D} = \{(x_i, y_i)\}_{i=1}^{n}$ 가 조건부 독립이고 동일 분포(i.i.d.)를 따른다고 하자. 모수 $\theta$ 를 추정하는 두 대표 방법이 MLE 와 MAP 다.

**1. MLE 와 MAP 의 정의**

- **최대우도추정(MLE)**: 데이터를 관측할 가능도(likelihood)를 최대화하는 모수를 찾는다.
  $$\hat{\theta}_{\mathrm{MLE}} = \arg\max_{\theta} p(\mathcal{D} \mid \theta) = \arg\max_{\theta} \sum_{i=1}^{n} \ln p(y_i \mid x_i, \theta)$$
- **최대사후확률추정(MAP)**: 사전분포 $p(\theta)$ 를 도입해 베이즈 정리 $p(\theta \mid \mathcal{D}) = \frac{p(\mathcal{D} \mid \theta) p(\theta)}{p(\mathcal{D})}$ 로 사후분포를 구하고, 그 최빈값(mode)을 찾는다. 분모 $p(\mathcal{D})$ 는 $\theta$ 와 무관하므로 생략할 수 있다.
  $$\hat{\theta}_{\mathrm{MAP}} = \arg\max_{\theta} p(\theta \mid \mathcal{D}) = \arg\max_{\theta} \left[\sum_{i=1}^{n} \ln p(y_i \mid x_i, \theta) + \ln p(\theta)\right]$$

| 구분 | 최적화 대상 | 사전 지식 반영 | 출력 형태 | 재매개화 불변성 |
|---|---|---|---|---|
| MLE | $\ln p(\mathcal{D} \mid \theta)$ | 없음(균일 사전과 유사) | 점추정 1개 | 불변 |
| MAP | $\ln p(\mathcal{D} \mid \theta) + \ln p(\theta)$ | 사전분포 $p(\theta)$ | 점추정 1개(최빈값) | 비불변 |
| 완전 베이즈 | 사후분포 $p(\theta \mid \mathcal{D})$ 전체 | 사전분포 $p(\theta)$ | 모수 분포·예측 적분 | 예측 분포 불변 |

**2. 로지스틱 회귀의 L2 정규화 유도**

이진 로지스틱 회귀는 $p(y_i = 1 \mid x_i, w) = \sigma(w^\top x_i)$ 로 모델링한다. 음의 로그우도는 이진 교차 엔트로피다.

$$\mathcal{L}_{\mathrm{NLL}}(w) = -\sum_{i=1}^{n} \left[ y_i \ln \sigma(w^\top x_i) + (1 - y_i)\ln(1 - \sigma(w^\top x_i)) \right]$$

여기에 각 가중치 성분이 평균 0, 분산 $\tau^2$ 인 독립 가우시안 사전분포 $w \sim \mathcal{N}(0, \tau^2 I_d)$ 를 따른다고 가정하자.

$$\ln p(w) = -\frac{d}{2}\ln(2\pi\tau^2) - \frac{1}{2\tau^2}\|w\|_2^2$$

로그 사후확률을 최대화하는 것은 음의 로그 사후확률을 최소화하는 것과 같다. $w$ 와 무관한 상수항을 버리면 다음 식을 얻는다.

$$\hat{w}_{\mathrm{MAP}} = \arg\min_{w} \left[ \mathcal{L}_{\mathrm{NLL}}(w) + \frac{1}{2\tau^2}\|w\|_2^2 \right]$$

목적함수를 $\mathcal{L}_{\mathrm{NLL}}(w) + \frac{\lambda}{2}\|w\|_2^2$ 로 쓰면 $\lambda = \frac{1}{\tau^2}$ 이다(계수 $1/2$ 없이 $\lambda\|w\|_2^2$ 로 쓰면 $\lambda = \frac{1}{2\tau^2}$). 즉 사전분산 $\tau^2$ 가 작을수록(가중치가 0 근처라는 믿음이 강할수록) 정규화 강도 $\lambda$ 가 커진다. 실무에서는 절편 항에 이 사전분포를 씌우지 않는 경우가 많다.

**3. 라플라스 사전분포와 L1 정규화**

각 가중치에 평균 0, 스케일 $b > 0$ 인 독립 라플라스 사전분포 $p(w_j) = \frac{1}{2b}\exp\left(-\frac{|w_j|}{b}\right)$ 를 두면 음의 로그 사전확률은 다음과 같다.

$$-\ln p(w) = d\ln(2b) + \frac{1}{b}\|w\|_1$$

따라서 라플라스 사전분포의 MAP 는 계수 $\lambda = \frac{1}{b}$ 인 **L1 정규화**와 같다. 라플라스 분포는 0에서 뾰족하게 솟은 형태여서 일부 가중치를 정확히 0으로 밀어내는 희소 해를 유도한다.

**4. 표본이 커질 때 MLE 와 MAP 의 관계**

- 로그우도 항 $\sum_{i=1}^{n} \ln p(y_i \mid x_i, \theta)$ 는 표본 수 $n$ 에 비례해 $O(n)$ 으로 커진다.
- 반면 고정된 사전분포 항 $\ln p(\theta)$ 는 $n$ 과 무관한 $O(1)$ 이다.
- 따라서 $n \to \infty$ 이고 사전분포가 참 모수 근방에서 양의 밀도를 가지면, 가능도가 사전분포를 압도해 정칙 조건 아래 $\hat{\theta}_{\mathrm{MAP}}$ 는 $\hat{\theta}_{\mathrm{MLE}}$ 에 수렴한다.
- 반대로 $n$ 이 작거나 피처 차원이 크면 사전분포의 영향이 크게 남아 과적합과 계수 발산을 억제한다.

**5. MAP 의 두 가지 이론적 한계**

- **불확실성 손실(완전 베이즈와의 차이)**: MAP 는 사후분포에서 최빈값 한 점만 고르는 점추정이다. 사후분포의 분산, 치우침, 다봉성 정보를 모두 버리므로 불확실성이 큰 입력에서도 과신할 수 있다. 완전 베이즈는 예측 시 사후분포 전체에 걸쳐 적분한다.
  $$p(y_* \mid x_*, \mathcal{D}) = \int p(y_* \mid x_*, \theta)\,p(\theta \mid \mathcal{D})\,d\theta$$
  이 적분은 고차원에서 닫힌 꼴로 구하기 어려워 MCMC 나 변분 추론 같은 근사 기법이 필요하다.
- **재매개화 비불변성**: 일대일 매끄러운 변환 $\phi = g(\theta)$ 에 대해 MLE 는 우도 함수의 함숫값이 그대로 보존되므로 $\hat{\phi}_{\mathrm{MLE}} = g(\hat{\theta}_{\mathrm{MLE}})$ 가 성립한다. 그러나 사후 밀도함수는 변수 변환 시 야코비안 행렬식이 곱해진다.
  $$p_{\phi}(\phi \mid \mathcal{D}) = p_{\theta}(g^{-1}(\phi) \mid \mathcal{D})\left|\det \frac{\partial g^{-1}(\phi)}{\partial \phi}\right|$$
  비선형 변환에서는 야코비안이 $\phi$ 에 따라 변하므로 최빈값의 위치가 이동해 일반적으로 $\hat{\phi}_{\mathrm{MAP}} \neq g(\hat{\theta}_{\mathrm{MAP}})$ 이다.
