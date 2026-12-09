---
id: boost-ml-027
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
  by: claude-code
  model: rule-based/extract_interview@1 + claude-sonnet-5-5
  at: '2026-12-10'
followUps:
- id: boost-ml-027-f1
  order: 1
  promptMd: 제곱오차의 기대 일반화 오차를 편향, 분산, 줄일 수 없는 잡음으로 분해하고, 랜덤 포레스트의 깊이와 트리 수가 각 항에 어떤 영향을 주는지 설명하세요.
  hintKo: 학습 세트를 여러 번 다시 뽑았을 때 평균 예측과 개별 예측이 어떻게 달라지는지 생각하세요.
  rubricKeywords:
  - 기대 오차 = bias² + variance + irreducible noise
  - 깊은 개별 트리는 낮은 편향·높은 분산
  - 깊이 제한은 편향 증가·분산 감소
  - 트리 평균은 주로 분산 감소
  - 관측 잡음은 모델 복잡도로 제거 불가
  modelAnswerKo: '회귀에서 $y=f(x)+\epsilon$, $\mathbb{E}[\epsilon]=0$라면 새 학습 세트와 새 표본에 대한 제곱오차의 기댓값은 편향 제곱, 분산, 잡음 분산으로 나뉩니다. 편향은 여러 학습 세트에서 얻은 평균 예측이 참 함수와 얼마나 다른지, 분산은 학습 세트가 바뀔 때 예측이 얼마나 흔들리는지입니다. 잡음은 같은 입력에서도 달라지는 관측 오차라 모델만 복잡하게 해 제거할 수 없습니다.


    깊은 개별 트리는 학습 데이터를 잘 맞춰 편향은 작지만 분산이 큽니다. 깊이를 제한하거나 리프 최소 표본 수를 늘리면 분산은 줄고 편향은 커집니다. 랜덤 포레스트에서 트리를 평균하면 개별 트리의 편향을 크게 바꾸기보다 분산을 줄이며, 트리를 더 추가할수록 이득은 포화합니다. 검증 곡선으로 깊이와 트리 수를 따로 조정해야 합니다.'
  maxScore: 10
- id: boost-ml-027-f2
  order: 2
  promptMd: 증가 추세가 있는 시계열 회귀에서 랜덤 포레스트로 훈련 기간 이후를 예측하면 어떤 문제가 생기며, 어떻게 보완하겠습니까?
  hintKo: 회귀 트리 리프 값과 그 평균이 훈련 타깃 범위를 벗어날 수 있는지 보세요.
  rubricKeywords:
  - 리프는 훈련 타깃 평균
  - 훈련 범위 밖으로 외삽하지 못하고 포화
  - 추세 제거·차분 뒤 잔차 모델링
  - 선형 모델과 결합
  - 시간 순서 검증
  modelAnswerKo: '회귀 트리의 리프 값은 그 리프에 속한 훈련 타깃의 평균이고 포레스트도 그 값들의 평균입니다. 따라서 예측은 훈련 타깃 범위를 벗어나 외삽하지 못하며, 시간이 훈련 범위를 지나면 마지막 구간 값 근처에서 평평해져 실제 증가를 과소 예측합니다.


    선형 추세를 먼저 적합해 뺀 잔차에 포레스트를 적용했다면 예측에 추세를 다시 더합니다. 1차 차분을 모델링했다면 마지막 관측값에서 예측 차분을 시간 순서대로 누적해 원래 수준으로 복원합니다. 선형 모델과 트리 모델을 결합하는 방법도 있습니다. 무작위 분할은 미래 정보를 학습에 섞어 이 문제를 숨기므로 반드시 시간 순서로 가장 최근 구간을 검증해야 합니다.'
  maxScore: 10
- id: boost-ml-027-f3
  order: 3
  promptMd: 추론 지연 때문에 포레스트의 트리 수를 50개에서 10개로 줄여야 합니다. 트리 수와 깊이가 편향·분산과 비용에 미치는 영향을 비교하고, 별도 검증 세트 없이 어떻게 판단할지 말하세요.
  hintKo: 부트스트랩에서 한 샘플이 뽑히지 않은 트리의 예측을 활용하세요.
  rubricKeywords:
  - 비용은 트리 수×평균 깊이에 비례
  - 트리 수 감소는 평균의 분산 증가
  - 깊이 제한은 편향 증가·분산 감소
  - OOB 오차로 트리 수 선택
  - 증류·가지치기 대안
  modelAnswerKo: '추론 비용은 대략 트리 수와 평균 깊이의 곱에 비례합니다. 트리 수를 줄이면 평균의 편향은 거의 그대로지만 $(1-\rho)\sigma^2/B$ 항이 커져 분산이 증가합니다. 깊이나 `min_samples_leaf`를 제한하면 개별 트리가 단순해져 편향은 커지고 분산은 줄어듭니다.


    각 샘플을 그 샘플이 부트스트랩에 포함되지 않은 트리들로만 예측하는 OOB 오차를 그려, 트리를 늘려도 오차가 더 줄지 않는 지점을 찾을 수 있습니다. 다만 트리가 10개면 표준 부트스트랩에서 샘플당 OOB 트리가 평균 약 3.7개뿐이고 OOB 예측이 없는 샘플도 생길 수 있습니다. 유효 OOB 표본 비율과 반복 시드 변동을 함께 보고 실제 추론 지연도 측정합니다. 목표를 못 맞추면 가지치기나 큰 포레스트의 출력을 작은 모델로 학습하는 증류도 비교합니다.'
  maxScore: 10
---

## 문제

50개의 작은 의사결정 나무는 큰 의사결정 나무보다 괜찮을까요? 왜 그렇게 생각하나요?

## 해설

50개의 작은 의사결정 나무는 앙상블에서 `Bagging` 기법을 사용한 모델로 볼 수 있다. 따라서 Bagging의 대표적인 방법인 `Random Forest` 방법이 왜 좋은지 설명하는 것으로, 왜 50개의 작은 의사결정 나무가 더 나은지 설명하고자 한다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/random-forest-bagging.png)

큰 트리는 작은 편향(bias)와 큰 분산(variance)를 갖기 때문에, 매우 깊이 성장한 트리는 훈련데이터에 대해 과적합(overfitting)하게 된다. Random Forest 방식으로 학습하면, 트리들의 편향은 그대로 유지하면서, **여러 데이터셋/여러 경우에 대해 학습하기 떄문에 분산을 감소**시킬 수 있다. 또한 한 개의 결정트리의 경우, train 데이터에 있는 노이즈에 대해 매우 민감하지만, 여러 트리들을 만들면서 평균을 내면, **노이즈에 대해 강인**해질 수 있다. 따라서 하나의 깊은/큰 의사결정 나무보다 50개의 작은 의사결정 나무가 더 좋은 모델을 완성시킨다고 할 수 있다.

> **Bagging(Bootstrap Aggregating)**

Bagging은 Bootstrap(반복, 복원추출)하고, 이를 Aggregation(집계)하는 방법이다. 원래 데이터셋에 대해서 여러개의 작은 데이터셋 N개를 샘플링해서 만든다음, 각각의 데이터를 작은 모델 N개로 학습을 시킨다. 그 다음 학습된 N개의 모델을 모두 하나로 합쳐서 최종적인 모델로 사용하는 방법론을 의미한다. 결국, 병렬적으로 데이터를 나누어 여러 개의 모델을 동시에 학습시키는 방법이다.

> **Random Forest**

Random Forest는 여러 의사 결정 나무를 생성한 후에 다수결(hard voting) 또는 평균(soft voting)에 따라 출력을 예측하는 알고리즘이다. 즉 의사 결정 나무와 bagging을 혼합한 형태라고 볼 수 있다. Random Forest의 특징은 bootstrap을 이용하여 학습 데이터셋에서 다양한 샘플을 추출하여 일부만 한번의 학습에 사용한다는 것이다. 데이터 샘플링 및 변수 선택을 통해 의사 결정 나무의 다양성을 확보할 수 있다. 이를 통해 예측의 변동성이 줄어들고, 과적합을 방지할 수 있어 결측치에 대해 강건하다는 장점을 가진다. 그러나 데이터의 수가 많아지면 의사결정나무에 비해 속도가 크게 떨어지고, 결과에 대한 해석이 어렵다는 단점이 있다.

**References**
- [Bagging, Boosting, Bootstrapping - 곽동현, New Sight](https://newsight.tistory.com/247)
- [Bagging(Bootstrap aggregating, 배깅)알고리즘 - InCastle](https://m.blog.naver.com/PostView.nhn?blogId=ysd2876&logNo=221219689884&proxyReferer=https:%2F%2Fwww.google.com%2F)
- [머신러닝: Random Forest 특징, 개념, 장점, 단점](https://jjeongil.tistory.com/908)
