---
id: boost-ml-029
topicId: machine-learning
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- rs
- ds
reviewTarget:
  noteId: boost-ml-index
status: draft
generation:
  by: antigravity
  model: rule-based/extract_interview@1 + gemini-4-neon
  at: '2026-12-10'
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  reasons:
  - 1차 codex 검수 fail(지적 반영, fix/mle-gemini-boost-2) 뒤 재검수 pass
  - 재검수에서 남은 지적 P1·P2 4건(그중 반복 2건)은 코디네이터 지시로 이 PR 에서 반영하지 않음
  at: '2026-12-14'
followUps:
- id: boost-ml-029-f1
  order: 1
  promptMd: OLS 추정량 $\hat{\beta}=(\mathbf{X}^\top \mathbf{X})^{-1}\mathbf{X}^\top \mathbf{y}$가 최소분산 선형 불편추정량(BLUE)이 되기 위한 가우스-마르코프 가정을 설명하고, 오차항의 정규성 가정이 추가될 때 최대우도추정(MLE) 및 이분산성 하의 가중최소제곱(WLS)과 어떻게 연결되는지 설명하세요.
  hintKo: 불편성과 최소분산에 필요한 가정, 그리고 정규성 추가가 가져오는 통계적 성질을 구분해 보세요.
  rubricKeywords:
  - 선형성·완전열계수·조건부 평균 0 가정
  - 동분산성·무상관성 하에서 가우스-마르코프 BLUE 성립
  - 정규성 가정 시 OLS와 MLE 일치 및 유한표본 검정 가능
  - 이분산성에서는 OLS가 불편하지만 비효율적
  - 오차 분산 역수 가중치를 쓰는 WLS로 효율 회복
  modelAnswerKo: 'OLS가 모든 선형 불편추정량 중 최소 분산을 갖는 BLUE가 되려면 다섯 가지 가우스-마르코프 가정이 필요합니다. 파라미터에 대한 선형성, 설계 행렬의 완전 열계수($\mathbf{X}^\top \mathbf{X}$ 가역), 오차항의 조건부 평균 0($\mathbb{E}[\epsilon \mid \mathbf{X}]=0$), 동분산성과 무상관성($\operatorname{Cov}(\epsilon \mid \mathbf{X})=\sigma^2 \mathbf{I}$)입니다. 여기서 오차항의 정규성은 BLUE 성립의 필수 조건이 아닙니다.


    여기에 정규성 가정 $\epsilon \mid \mathbf{X} \sim \mathcal{N}(0, \sigma^2 \mathbf{I})$이 추가되면 로그우도 최대화가 잔차 제곱합 최소화와 일치해 OLS가 MLE와 같아지며, 유한표본에서도 $t$ 검정과 $F$ 검정이 정확히 성립합니다. 반면 이분산성($\operatorname{Cov}(\epsilon \mid \mathbf{X})=\mathbf{\Sigma}$, 대각행렬)이 존재하면 OLS 추정량은 여전히 불편하지만 일반적으로 최소 분산을 잃고(설계에 따라 GLS 와 같아지는 경우도 있습니다), 동분산을 가정한 표준오차 추정치가 왜곡됩니다. 이때 분산의 역수를 가중치 행렬 $\mathbf{W}=\mathbf{\Sigma}^{-1}$로 두는 WLS 추정량 $(\mathbf{X}^\top \mathbf{W}\mathbf{X})^{-1}\mathbf{X}^\top \mathbf{W}\mathbf{y}$를 사용하면 BLUE 성질을 회복합니다.'
  maxScore: 10
- id: boost-ml-029-f2
  order: 2
  promptMd: 특성 간 다중공선성이 강해 설계 행렬 $\mathbf{X}$의 조건수가 $\kappa(\mathbf{X})=10^4$일 때 정규방정식 $(\mathbf{X}^\top \mathbf{X})^{-1}\mathbf{X}^\top \mathbf{y}$를 직접 푸는 것이 왜 위험한지 설명하고, 수치적·통계적 해결책을 비교하세요.
  hintKo: 행렬을 제곱할 때 조건수가 어떻게 변하는지, 그리고 공분산 행렬의 역행렬이 계수 분산에 미치는 영향을 연결하세요.
  rubricKeywords:
  - 정규방정식은 조건수를 제곱해 10의 8제곱으로 증폭
  - 유효 자릿수 손실과 특이행렬 시 역행렬 불가
  - 계수 추정치 분산 폭증과 부호 불안정성
  - QR 분해·SVD로 행렬 제곱 없이 수치 안정성 확보
  - 표준화 및 릿지 정규화로 편향-분산 트레이드오프 제어
  modelAnswerKo: '정규방정식은 $\mathbf{X}^\top \mathbf{X}$를 명시적으로 구성하므로 조건수가 제곱되어 $\kappa(\mathbf{X}^\top \mathbf{X})=\kappa(\mathbf{X})^2=10^8$로 폭증합니다. 배정밀도 부동소수점(float64)은 약 15~17자리의 유효 숫자를 가지므로 조건수가 $10^8$에 이르면 절반에 가까운 유효 자릿수가 손실되어 수치 오차가 크게 커집니다. 완전 공선성이 있거나 $p > n$이면 $\mathbf{X}^\top \mathbf{X}$가 특이행렬이 되어 역행렬 자체가 존재하지 않습니다. 통계적으로도 $\operatorname{Cov}(\hat{\beta} \mid \mathbf{X})=\sigma^2(\mathbf{X}^\top \mathbf{X})^{-1}$에서 작은 고유값 방향의 분산이 폭증해 데이터가 조금만 바뀌어도 계수 크기와 부호가 심하게 흔들립니다.


    수치적 안정성은 $\mathbf{X}^\top \mathbf{X}$를 만들지 않고 QR 분해나 SVD(유사역행렬)로 해를 구해 정규방정식을 만들 때 생기는 오차 증폭을 피합니다(잔차가 큰 문제에서는 해의 민감도에 $\kappa(\mathbf{X})^2\tan\theta$ 항이 남을 수 있습니다). 다만 이는 수치 오차만 줄일 뿐 다중공선성으로 인한 통계적 분산 폭증은 해결하지 못합니다. 통계적 안정화에는 피처 표준화 후 릿지 회귀 $(\mathbf{X}^\top \mathbf{X}+\lambda \mathbf{I})^{-1}\mathbf{X}^\top \mathbf{y}$처럼 모든 고유값에 $\lambda > 0$을 더해 약간의 편향과 맞바꾸어 분산을 크게 줄이거나, 중복 피처 제거·주성분 회귀를 병행합니다.'
  maxScore: 10
- id: boost-ml-029-f3
  order: 3
  promptMd: 샘플 수 $n=10^7$, 특성 수 $p=5 \times 10^4$인 대규모 희소 데이터에서 선형 회귀를 학습해야 합니다. 닫힌해 정규방정식(Cholesky), 밀집 QR/SVD, 그리고 반복 최적화(CG/LSQR·미니배치 SGD)의 시간·공간 복잡도를 비교하고 실무 선택 기준을 제시하세요.
  hintKo: 특성 수 제곱에 비례하는 행렬 메모리와 희소 행렬-벡터 곱의 비용을 직접 계산해 비교해 보세요.
  rubricKeywords:
  - 정규방정식 행렬 저장만 약 20GB이고 분해는 p 세제곱 비용
  - 밀집 QR·SVD는 n×p 메모리로 수 TB가 필요해 불가
  - CG·LSQR·SGD는 희소 행렬-벡터 곱으로 반복당 nnz 비용
  - 파라미터 벡터 메모리가 O(p)로 수백 KB 수준
  - 스트리밍·분산 환경과 정규화 형태에 따른 최적화기 선택
  modelAnswerKo: '정규방정식은 $\mathbf{X}^\top \mathbf{X}$ 구성에 밀집 기준 $O(np^2)$, Cholesky 분해에 $O(p^3)$ 연산이 들며, $p=5 \times 10^4$일 때 $p^2=2.5 \times 10^9$개 원소를 float64로 저장하는 데만 약 20GB가 필요합니다. 희소 입력이라도 $\mathbf{X}^\top \mathbf{X}$는 쉽게 밀집화되어 메모리와 $O(p^3)$ 분해 시간이 병목이 됩니다. 밀집 QR이나 SVD는 $O(np^2)$ 시간뿐 아니라 $np=5 \times 10^{11}$ 원소(float64 기준 약 4TB)를 전개해야 해 단일 머신에서 사실상 불가능합니다.


    반면 켤레기울기법(CG), LSQR, 미니배치 SGD, L-BFGS 같은 반복법은 $\mathbf{X}\mathbf{v}$와 $\mathbf{X}^\top \mathbf{u}$ 형태의 희소 행렬-벡터 곱만 수행하므로 LSQR·CG 의 반복당 시간이 $O(\operatorname{nnz}(\mathbf{X}) + n + p)$이고(미니배치 SGD 는 배치의 비영 원소 수에 비례), 작업 메모리도 입력 행렬을 빼면 $O(n+p)$ 수준입니다(float64 기준 길이 $p$ 벡터 약 400KB, 길이 $n$ 벡터 약 80MB). 실무에서는 $p$가 수천 이하이고 밀집이면 QR/SVD나 스트리밍 정규방정식을 쓰지만, 이처럼 대규모 희소 데이터에서는 L2 정규화 선형 해가 필요하면 LSQR·CG를, 스트리밍 학습이나 L1·ElasticNet 정규화가 필요하면 미니배치 SGD·SAGA, 또는 L1 의 비매끄러움을 처리하는 OWL-QN 같은 L-BFGS 변형을 선택합니다.'
  maxScore: 10
---

## 문제

OLS(ordinary least square) Regression의 공식은 무엇인가요?

## 해설

**최소자승법(OLS, Ordinary Least Squares)** 이란, 산점도를 통해 데이터의 분포 그래프를 그릴때, 이 데이터들의 경향을 알기 위한 최적의 추세선을 그리기 위한 방법 중 하나이다. OLS는 근사적으로 구하려는 해와 실제 해의 오차의 제곱의 합이 최소가 되는 해를 구하는 방법이다.

OLS Regression은 회귀를 통해서 방정식의 상수 값들을 추정하는 데에 사용된다. n개의 입력값과 그에 대응하는 출력값 $(x_i, y_i)(1\leq i\leq n)$이 있고, 이 계의 방정식이 변수 $x$와 $\beta=(\beta_0, \beta_1, \cdots , \beta_k )$인 상수 $\beta$에 대한 식 $f(x, \beta)$으로 주어질 때, $\sum_i(y_i - f(x_i, \beta))^{2}$ 의 값을 최소로 만드는 $\beta$를 구하는 것이 문제의 목표이다.

추정하고자 하는 파라미터 β에 대한 표현식을 다음과 같이 구할 수 있다.

$$
{\hat {\beta}}=(\mathbf {X}^{\rm {T}}\mathbf {X})^{-1}\mathbf {X}^{\rm {T}}\mathbf {y} = {\big (} ~ {\textstyle \sum }\mathbf x_i \mathbf x_i^{\rm {T}}\,{\big )}^{-1}{\big (} ~ {\textstyle \sum }\mathbf x_i y_i ~ {\big)}
$$

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/ols.png)

예를들어, 7개 데이터의 경향을 나타내는 추세선을 `그림2`와 같이 그렸다고 하자.
이때 실제 데이터의 y값(실제값)과 추세선의 y값(예측값)의 차를 **잔차(Residual)** 라고 한다. (아래 그래프에서 잔차는 점선으로 표시)
최소자승법은 이 **잔차의 제곱의 합(RSS, Residual Sum of Squares)을 최소로 하는 (가중치 벡터를 구하는) 방법**이다.
잔차 제곱의 합은 `그림3`의 `TOTAL AREA`에 해당하는 넓이와 같다.

잔차 제곱의 합을 구하는 식은 아래와 같다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/rss.png)

파란색 추세선보다 보라색 추세선의 잔차제곱의 합이 더 작다. 따라서 파란색 추세선보다 보라색 추세선이 위 7개의 데이터를 더 잘 표현해주는 추세선임을 알 수 있다.
이렇게 잔차 제곱의 합을 최소로 하는 방법이 최소자승법이며, 최소자승법을 활용하여 데이터를 가장 잘 표현하는 선형 회귀선을 그릴 수 있다.

> **💡 OLS vs. MSE**
>
> - OLS(Ordinary Least Square): 선형 회귀 모델을 만들기 위한 선횡 최소 제곱법, 모델을 만들때 사용한다.
> - MSE(Mean Square Error): 모델 성능 평가 지표, 모델을 평가할 때 사용한다.

**References**
- [DATA-17.최소자승법(OLS)을 활용한 단순 선형 회귀 - 귀퉁이 서재](https://bkshin.tistory.com/entry/DATA-17-Regression)
- [선형회귀 - 위키백과](https://ko.wikipedia.org/wiki/%EC%84%A0%ED%98%95_%ED%9A%8C%EA%B7%80#Ordinary_least_squares)
- [최소제곱법 - 위키백과](https://ko.wikipedia.org/wiki/%EC%B5%9C%EC%86%8C%EC%A0%9C%EA%B3%B1%EB%B2%95)
- [데이터분석 9.회귀모형 - 집밖은 위험해 OTL](https://throwexception.tistory.com/943)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 보충**: 원문은 MSE 를 "모델을 평가할 때 쓰는 지표" 로만 설명하지만, 같은 훈련 표본에서 $\mathrm{MSE} = \mathrm{RSS}/n$ 이므로 훈련 MSE 를 최소화하는 계수가 곧 OLS 계수다. MSE 는 학습 목적함수이자 별도 평가 데이터의 성능 지표로도 쓰인다.
