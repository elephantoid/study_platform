---
id: boost-dl-021
topicId: deep-learning
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- rs
- ds
reviewTarget:
  noteId: boost-dl-index
status: draft
generation:
  by: antigravity
  model: rule-based/extract_interview@1 + gemini-4-neon
  at: '2026-12-10'
followUps:
- id: boost-dl-021-f1
  order: 1
  promptMd: 헤시안 행렬(Hessian)의 고유값 관점에서 엄격한 극소점과 안장점(saddle point)을 구분하고, 고차원 손실 곡면에서 안장점이 많아도 풀배치 경사하강법(Full-batch GD)이 정체될 수 있는 이유와 SGD가 이를 탈출하는 원리를 설명하세요. 아울러 원 해설의 고차원 확률 직관이 가진 한계도 짚어 주세요.
  hintKo: 고유값 부호 조합에 따른 임계점 분류와 기울기가 0에 가까운 안장점 주변에서의 미니배치 잡음 역할을 생각하세요.
  rubricKeywords:
  - 헤시안 모든 고유값이 양수면 엄격한 극소점, 양·음 혼재면 안장점
  - 안장점 근처는 기울기가 매우 작아 풀배치 GD가 오래 정체
  - SGD의 미니배치 잡음이 음의 곡률 방향 섭동을 제공해 탈출 촉진
  - 고유값 부호 독립 가정의 지수적 희소성 직관은 실제 신경망과 괴리
  - 과매개변수화·아키텍처 구조가 손실 곡면 연결성에 핵심 역할
  modelAnswerKo: '기울기 $\nabla L(\theta) = 0$인 임계점에서 헤시안 행렬 $H = \nabla^2 L(\theta)$의 모든 고유값이 양수($\lambda_{\min} > 0$)이면 엄격한 극소점이고, 양의 고유값과 음의 고유값이 함께 존재하면 엄격한 안장점, 어느 고유값이라도 $0$이면 퇴화(degenerate) 임계점입니다(퇴화이면서 음의 고유값이 있으면 안장점이고, $x^4$ 의 원점처럼 퇴화여도 극소점일 수 있습니다). 안장점에는 손실이 감소하는 음의 곡률 방향이 존재하지만, 안장점 근처에서는 기울기 크기 자체가 매우 작아 풀배치 경사하강법이 안정 다양체(stable manifold)에 가깝게 진입하면 탈출하는 데 매우 긴 시간이 걸립니다. 반면 SGD는 미니배치 표본 추출로 생기는 분산 잡음이 매 스텝 무작위 섭동으로 작용하고, 이 잡음이 음의 곡률 방향 성분을 충분히 가지면 그 방향으로 파라미터를 밀어내 엄격한 안장점을 훨씬 빠르게 빠져나옵니다.


    한편 원 해설처럼 $d$개 축의 곡률 부호가 서로 독립이라 극소점 비율이 $2^{-d}$에 가깝다는 설명은 무작위 함수나 스핀 글래스(spin-glass) 모형에서 빌려온 직관일 뿐, 실제 신경망의 헤시안 고유값은 계층 구조와 데이터 상관관계 때문에 강하게 종속되어 있어 그대로 성립하지 않습니다. 실제로 용량이 부족한 소규모 신경망이나 특정 비선형 구조에서는 나쁜 극소점이 존재할 수 있습니다. 현대 딥러닝이 잘 최적화되는 배경에는 고차원성 자체뿐 아니라 과매개변수화(overparameterization), 잔차 연결, 정규화 기법이 낮은 손실 계곡들을 넓게 연결해 주는 구조적 효과가 크게 작용합니다.'
  maxScore: 10
- id: boost-dl-021-f2
  order: 2
  promptMd: 학습 손실이 전역 최솟값에 가깝게 0 근처까지 떨어졌는데도 검증 성능이 크게 저하되는 경우가 있습니다. 손실 곡면의 평탄도(flat vs sharp minima)와 배치 크기·학습률의 관계로 이 현상을 설명하고, 반대로 실제 최적화 자체가 정체되거나 나쁜 해에 갇히는 실패 사례와 해결책을 구분해 설명하세요.
  hintKo: 일반화 실패(날카로운 최솟값)와 최적화 실패(죽은 ReLU·기울기 소실)의 증상과 원인을 분리해서 접근하세요.
  rubricKeywords:
  - 날카로운 최솟값은 작은 섭동·분포 이동에 손실이 크게 변하기 쉬워 일반화에 불리하다는 경험적 경향(재매개화로 날카로움이 바뀌는 한계)
  - 작은 배치·적절한 학습률의 SGD 잡음이 평탄한 영역 탐색 유도
  - 재매개변수화에 따른 곡률 척도 변화 한계 인지
  - 죽은 ReLU·활성화 포화·초기화 불량은 최적화 정체 유발
  - 잔차 연결·정규화·적절한 초기화·활성화 교체로 곡면 개선
  modelAnswerKo: '학습 손실이 0에 수렴해도 검증 손실이 높다면 최적화 실패가 아니라 일반화 문제입니다. 직관적으로 헤시안 최대 고유값이 큰 날카로운(sharp) 최솟값은 학습 분포와 검증 분포 사이의 작은 이동에도 손실이 급격히 상승하기 쉽고, 곡률이 완만한 평탄한(flat) 최솟값은 섭동에 덜 민감합니다. 다만 신경망 가중치를 스케일링하면 같은 함수라도 절대 곡률이 바뀔 수 있으므로 상대적·정규화된 평탄도로 해석해야 합니다. 작은 배치 크기와 충분한 학습률 조합은 SGD 잡음 규모($\propto \eta / B$)를 키워 좁은 계곡에서 튕겨 나오고 더 넓은 영역으로 수렴하게 돕는 경향이 있으며, 초대형 배치 학습에서는 학습률 스케일링·워밍업이나 SAM 같은 기법으로 일반화 저하를 보완합니다.


    반대로 학습 손실 자체가 내려가지 않는 최적화 실패는 흔히 안장점보다 기울기 전달 붕괴나 표현 병목에서 비롯됩니다. 대표적으로 학습률이 지나치게 크거나 편향이 음수로 치우쳐 뉴런 출력이 영구적으로 0이 되는 죽은 ReLU(Dead ReLU), 시그모이드·하이퍼볼릭 탄젠트 계열의 포화 영역 진입, 부적절한 분산 초기화로 인한 기울기 소실·폭발이 있습니다. 이를 방지하려면 He/Xavier 초기화, GELU·LeakyReLU 같은 활성화 함수, LayerNorm·BatchNorm, 그리고 손실 곡면을 부드럽게 만들어 주는 잔차 연결(residual connection)과 학습률 워밍업을 결합해야 합니다.'
  maxScore: 10
- id: boost-dl-021-f3
  order: 3
  promptMd: 어떤 엄격한 안장점 주변에서 헤시안의 최대 양의 고유값이 $\lambda_+ = 100$, 음의 고유값이 $\lambda_- = -0.01$이라고 가정합니다. 표준 경사하강법(GD)이 양의 곡률 방향에서 발산하지 않기 위한 최대 학습률을 구하고, 학습률 $\eta = 0.01$일 때 음의 곡률 방향의 초기 오차 $10^{-6}$이 $10^{-1}$로 커져 안장점을 탈출하는 데 필요한 스텝 수를 계산하세요. 또한 모멘텀과 적응형 옵티마이저(Adam)가 이 병목을 어떻게 완화하는지 설명하세요.
  hintKo: 양의 고유값 방향의 안정성 조건과 음의 고유값 방향의 스텝당 지수 성장률을 구해 로그로 스텝 수를 계산하세요.
  rubricKeywords:
  - 오차가 줄려면 학습률 0.02(=2/100) 미만, 0.02 에서는 진동 유지, 넘으면 발산
  - 학습률 0.01에서 스텝당 성장 배수 1.0001로 약 11.5만 스텝 필요
  - 조건수 불균형이 안장점 탈출 속도를 극도로 제한
  - 모멘텀은 관성 누적으로 유효 이동을 키워 약 10배 수준 단축
  - Adam은 좌표별로 제곱 기울기 이동평균(비중심 2차 모멘트)의 제곱근으로 나눠 기울기가 작은 좌표의 유효 보폭 확대
  modelAnswerKo: '이차 근사 모델에서 경사하강법의 갱신식은 $\theta_{t+1} = (I - \eta H)\theta_t$입니다. 양의 곡률 방향 $\lambda_+ = 100$에서 진동 발산하지 않으려면 $|1 - \eta \lambda_+| < 1$, 즉 $\eta < 2/\lambda_+ = 0.02$여야 합니다. 안전한 값으로 $\eta = 0.01$을 선택하면 음의 곡률 방향 $\lambda_- = -0.01$에서의 스텝당 성장 배수는 $1 - \eta \lambda_- = 1 - (0.01)(-0.01) = 1.0001$에 불과합니다. 초기 섭동 $10^{-6}$이 $10^{-1}$로 $10^5$배 커지려면 $(1.0001)^T = 10^5$을 만족해야 하므로, $T = \frac{\ln(10^5)}{\ln(1.0001)} \approx \frac{11.513}{0.0001} \approx 115{,}135$스텝(약 11.5만 스텝)이 소요됩니다.


    이처럼 가파른 양의 곡률 방향 때문에 전역 학습률이 묶이면 완만한 음의 곡률 방향의 탈출이 극도로 느려지는 조건수(ill-conditioning) 병목이 발생합니다. 모멘텀(예: $\beta = 0.9$)을 도입하면 일관된 음의 곡률 방향 기울기가 누적되어 스텝당 성장 배수가 약 $1.00099$로 커지고(PyTorch 처럼 $v \leftarrow \beta v + g$ 형태로 같은 학습률을 쓸 때), 탈출 스텝 수가 약 1.16만 스텝으로 대략 10배 단축됩니다. Adam 같은 적응형 옵티마이저는 각 좌표의 기울기를 과거 제곱 기울기 이동평균의 제곱근($\sqrt{\hat{v}_t} + \epsilon$)으로 나누어 정규화하므로, 기울기가 작은 음의 곡률 방향에서도 유효 보폭을 크게 유지해 안장점 탈출을 가속합니다.'
  maxScore: 10
---

## 문제

Local Minima 문제에도 불구하고 딥러닝이 잘 되는 이유는?

## 해설

local minima 문제가 사실은 고차원(High Dimensional)의 공간에서는 발생하기 힘든, 매우 희귀한 경우이기 때문이다. 실제 딥러닝 모델에서는 weight가 수도없이 많으며, 그 수많은 weight가 모두 local minima에 빠져야 weight update가 정지되기 때문에 local minima는 큰 문제가 되지 않는다.

> **Local Minima 문제에도 불구하고 딥러닝이 잘 되는, 더 구체적인 이유**

고차원의 공간에서 모든 축의 방향으로 오목한 형태가 형성될 확률은 거의 0에 가깝다. 따라서, 고차원의 공간에서 대부분의 critical point는 local minima가 아니라 saddle point다. 그리고, 고차원의 공간에서 설령 local minima가 발생한다 하더라도 이는 global minimum이거나 또는 global minimum과 거의 유사한 수준의 에러 값을 갖는다. 왜냐하면, critical point에 포함된 위로 볼록인 방향 축의 비율이 크면 클수록 높은 에러를 가지기 때문이다.(실험적 결과) local minima는 위로 볼록인 경우가 하나도 없는 경우이기 때문에 결과적으로 매우 낮은 에러를 갖게 될 것이다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/saddle-point.png)

> **Critical point, Saddle point, Local minimum**

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/critical-saddle-point-and-local-minima.png)

- `critical point`: 일차 미분이 0인 지점이다. (local/global)minima, (local/global)maxima, saddle point를 가리킴
- `local minimum`: 모든 방향에서 극소값을 만족하는 점
- `global minimum`: 모든 방향에서 극소값을 만족하는 점 중에 가장 값이 작은 점(정답)
- `saddle point`: 어느 방향에서 보면 극대값이지만 다른 방향에서 보면 극소값이 되는 점

**References**
- [NeuralNetwork (3) Optimazation2 - Cornor's Blog](<https://wjddyd66.github.io/dl/NeuralNetwork-(3)-Optimazation2/>)
- [Local Minima 문제에 대한 새로운 시각 - 다크 프로그래머](https://darkpgmr.tistory.com/148)
- [05-1.심층 신경망 학습-활성화 함수, 가중치 초기화 - EXCELSIOR](https://excelsior-cjh.tistory.com/177)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 바로잡기**: 원문은 "수많은 weight 가 모두 local minima 에 빠져야 업데이트가 멈춘다" 고 설명하지만, 극소점은 가중치 하나하나가 아니라 파라미터 벡터 전체의 성질이다. 경사하강이 멈추는 조건은 기울기 $\nabla L = 0$ 이고, 이는 극소점뿐 아니라 안장점·극대점에서도 성립한다. 고차원에서 나쁜 극소점이 드문 이유는 아래 꼬리질문이 다룬다.
