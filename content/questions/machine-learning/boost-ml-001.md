---
id: boost-ml-001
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
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - '재검수: 이전 지적(P0 R² 정의) 해결 확인'
  at: '2026-12-15'
followUps:
- id: boost-ml-001-f1
  order: 1
  promptMd: 주택 가격 회귀에서 일부 고가 주택의 오차가 매우 큽니다. MAE, MSE·RMSE, RMSLE 중 어떤 지표를 고르며, 사업 비용이 과소예측과 과대예측에 비대칭이면 무엇을 쓰겠습니까?
  hintKo: 각 지표가 큰 잔차, 단위, 상대 오차, 음수 타깃을 어떻게 다루는지 비교하세요.
  rubricKeywords:
  - MAE는 큰 오차에 선형이라 이상치에 비교적 강건
  - MSE·RMSE는 큰 오차를 제곱해 강하게 벌점
  - RMSE는 타깃과 같은 단위
  - RMSLE는 상대 오차에 가깝지만 음수에 부적합
  - 비대칭 비용에는 quantile loss나 비용 함수 직접 사용
  modelAnswerKo: 'MAE는 잔차 절댓값을 써 큰 오차의 영향이 선형이므로 이상치가 많거나 전형적인 오차 크기가 중요할 때 적합합니다. MSE와 RMSE는 큰 오차를 제곱해 강하게 벌점하므로 고가 주택의 큰 실수를 특히 피해야 할 때 씁니다. RMSE는 타깃과 같은 단위라 해석하기 쉽지만 둘 다 이상치에 민감합니다.


    RMSLE는 비율 차이를 강조해 같은 금액 오차를 저가 주택에서 더 크게 보지만 음수 타깃이나 음수 예측에는 그대로 쓸 수 없습니다. 과소예측 비용이 더 크다면 대칭 지표 하나로는 목적을 담지 못하므로 해당 분위수의 quantile loss를 쓰거나 실제 사업 비용을 목적함수와 평가 지표로 직접 정의합니다. 여러 지표를 보고할 수는 있어도 모델 선택 기준은 운영 비용과 먼저 연결해야 합니다.'
  maxScore: 10
- id: boost-ml-001-f2
  order: 2
  promptMd: 클래스 비율이 90:5:5인 단일 라벨 다중 분류에서 micro, macro, weighted F1은 어떻게 다르며, 어떤 평균을 보고하겠습니까?
  hintKo: 단일 라벨 문제에서 한 오답이 전체 FP와 FN 합에 각각 몇 번 들어가는지 보세요.
  rubricKeywords:
  - 단일 라벨 다중 분류의 micro-F1은 정확도와 같음
  - macro는 클래스별 F1의 단순 평균
  - weighted는 지원 수 가중이라 다수 클래스에 지배
  - 소수 클래스가 중요하면 macro와 클래스별 지표
  - 혼동 행렬과 zero-division 규칙
  modelAnswerKo: 'micro는 모든 클래스의 TP·FP·FN을 먼저 합쳐 계산합니다. 단일 라벨 문제에서는 한 오답이 한 클래스의 FP와 다른 클래스의 FN으로 한 번씩 들어가므로 micro precision, recall, F1은 정확도와 같습니다. macro는 클래스별 F1의 단순 평균이라 세 클래스를 같은 비중으로 보고, weighted는 클래스별 표본 수로 가중합니다.


    90:5:5에서 다수 클래스만 잘 맞혀도 micro와 weighted는 높지만 macro는 소수 클래스 실패를 드러냅니다. 소수 클래스 오류가 중요하면 macro와 클래스별 지표를 주로 보고하고, 전체 샘플 정확성이 목적이면 micro도 함께 봅니다. 실제 양성이 없거나 예측 양성이 없는 클래스에서는 precision·recall 분모가 0일 수 있으므로 처리 규칙을 명시합니다. 실제 양성은 있지만 한 번도 맞히지 못한 클래스의 F1은 0이며, 혼동 행렬도 같이 제시합니다.'
  maxScore: 10
- id: boost-ml-001-f3
  order: 3
  promptMd: TPR 0.9, FPR 0.01이 두 환경에서 그대로인 분류기를 양성 비율 1%인 환경에서 0.1%인 환경으로 옮기면 precision은 어떻게 변하나요? FN 비용이 FP의 10배이고 확률이 보정되어 있다면 임계값은 어떻게 정합니까?
  hintKo: precision을 양성 비율, TPR, FPR로 풀고 두 결정의 기대 비용이 같아지는 확률을 구하세요.
  rubricKeywords:
  - precision은 양성 비율에 의존
  - 1%에서 약 0.48
  - 0.1%에서 약 0.083
  - 비용 기반 임계값 1/11
  - 확률 보정이 전제
  modelAnswerKo: '양성 비율을 $\pi$라 하면 precision은 $\pi\,\mathrm{TPR}/[\pi\,\mathrm{TPR}+(1-\pi)\,\mathrm{FPR}]$입니다. $\pi=0.01$이면 $0.009/(0.009+0.0099)\approx0.48$, $\pi=0.001$이면 $0.0009/(0.0009+0.00999)\approx0.083$입니다. TPR과 FPR이 같아도 양성이 희귀해지면 오탐 비중이 커집니다.


    양성 판정 비용은 $(1-p)C_{FP}$, 음성 판정 비용은 $pC_{FN}$이므로 $p>C_{FP}/(C_{FP}+C_{FN})=1/11$일 때 양성으로 정합니다. 이는 확률이 운영 분포에서 보정되어 있을 때만 맞으며, 양성 비율이 바뀌었다면 보정 상태도 다시 확인해야 합니다.'
  maxScore: 10
---

## 문제

알고 있는 metric에 대해 설명해주세요. (ex. RMSE, MAE, recall, precision ...)

## 해설

평가지표(metric)을 크게 **분류를 위한 평가지표**와 **회귀를 위한 평가지표**로 나눌 수 있다.

---

우선 <strong>분류 작업(task)</strong>에 적용할 수 있는 평가지표를 살펴보자.

> **정확도(accuracy)**

정확도는 **모델의 예측이 얼마나 정확한지**를 의미한다. 정확도는 <strong>(예측 결과가 동일한 데이터 개수)/(전체 예측 데이터 개수)</strong>로 계산할 수 있다. 하지만 라벨 불균형이 있는 데이터에서 정확도를 사용하면 안 된다. 예를 들면, 0과 1의 비율이 9:1인 데이터가 있다고 했을 때, 모두 0으로 예측하면 정확도가 90%가 나올 것이다. 이는 잘못된 판단이므로 정확한 판단을 위해서는 다른 지표를 사용해야 한다.

> **오차 행렬(confusion matrix)**

![오차 행렬](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/confusion-matrix.png)

오차 행렬은 **모델이 예측을 하면서 얼마나 헷갈리고 있는지를 보여주는 지표**이다. 주로 이진 분류에서 많이 사용하며 이진 분류에 대한 오차 행렬은 위의 그림처럼 같이 나타낼 수 있다. True Positive는 긍정으로 예측을 했는데 실제로 긍정인 경우를, False Positive는 긍정으로 예측했는데 실제로 부정인 경우를, False Negative는 부정으로 예측했는데 실제로 긍정인 경우를, True Negative는 부정으로 예측했는데 실제로 부정인 경우를 말한다. 위의 값을 바탕으로 모델이 어떤 오류를 발생시켰는지를 살펴볼 수 있다.

참고로 정확도는 <strong>(TN + TP) / (TN + FP + FN + TP)</strong>로 계산할 수 있다.

> **정밀도(precision), 재현율(recall)**

정밀도와 재현율은 **긍정 데이터 예측 성능에 초점을 맞춘 평가지표**이다. 정밀도란 **예측을 긍정으로 한 데이터 중 실제로 긍정인 비율**을 말하며, 재현율은 **실제로 긍정인 데이터 중 긍정으로 예측한 비율**을 말한다. 오차 행렬을 기준으로 정밀도는 <strong>TP / (FP + TP)</strong>으로, 재현율은 <strong>TP / (FN + TP)</strong>으로 계산할 수 있다.

정밀도와 재현율은 **트레이드오프 관계**를 갖는다. 정밀도는 FP를, 재현율은 FN을 낮춤으로써 긍정 예측의 성능을 높인다. 이 같은 특성 때문에 정밀도가 높아지면 재현율은 낮아지고 재현율이 높아지면 정밀도는 낮아진다. 가장 좋은 경우는 두 지표 다 적절히 높은 경우이다.

> **F1-Score**

**정밀도와 재현율 한 쪽에 치우치지 않고 둘 다 균형을 이루는 것**을 나타낸 것이 `F1-Score`이다. F1-Score는 정밀도와 재현율의 조화평균으로 계산할 수 있다.

$$
F_1 = \frac{2}{\frac{1}{\mathrm{recall}} + \frac{1}{\mathrm{precision}}} = 2 \cdot \frac{\mathrm{precision} \cdot \mathrm{recall}}{\mathrm{precision} + \mathrm{recall}}
$$

> **ROC-AUC**

![ROC AUC](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/roc-curve.png)

ROC는 **FPR(False Positive Rate)가 변할 때 TPR(True Positive Rate)가 어떻게 변하는지를 나타내는 곡선**을 말한다. 여기서 FPR이란 <strong>FP / (FP + TN)</strong>이고, TPR은 <strong>TP / (FN + TP)</strong>으로 재현율을 말한다. 그럼 어떻게 FPR을 움직일까? 바로 분류 결정 임계값을 변경함으로써 움직일 수 있다. FPR이 0이 되려면 임계값을 1로 설정하면 된다. 그럼 긍정의 기준이 높으니 모두 부정으로 예측될 것이다. 반대로 1이 되려면 임계값을 0으로 설정하여 모두 긍정으로 예측시키면 된다. 이렇게 임계값을 움직이면서 나오는 FPR과 TPR을 각각 x와 y 좌표로 두고 그린 곡선이 ROC이다.

AUC는 ROC 곡선의 넓이를 말한다. AUC가 높을수록 즉, AUC가 왼쪽 위로 휘어질수록 좋은 성능이 나온다고 판단한다. 즉, TPR이 높고 FPR이 낮을수록 예측 오류는 낮아지기 때문에 성능이 잘 나온다 볼 수 있다.

---

마지막으로 **회귀 작업**에 적용할 수 있는 평가지표를 살펴보자.

MAE(Mean Absolute Error)는 **예측값과 정답값 사이의 차이의 절대값의 평균**을 말한다.

$$
\mathrm{MAE} = \frac{1}{N} \sum^N_{i=1} |y_i - \hat{y}_i|
$$

MSE(Mean Squared Error)는 **예측값과 정답값 사이의 차이의 제곱의 평균**을 말하며, MAE와 달리 제곱을 했기 때문에 이상치에 민감하다.

$$
\mathrm{MSE} = \frac{1}{N} \sum^N_{i=1} (y_i - \hat{y}_i)^2
$$

RMSE(Root Mean Squared Error)는 **MSE에 루트를 씌운 값**을 말한다.

$$
\mathrm{RMSE} = \sqrt{\mathrm{MSE}} = \sqrt{\frac{1}{N} \sum^N_{i=1} (y_i - \hat{y}_i)^2}
$$

RMSLE(Root Mean Squared Logarithmic Error)는 RMSE와 비슷하나 **예측값과 정답값에 각각 로그를 씌워 계산**을 한다.

$$
\mathrm{RMSLE} = \sqrt{\frac{1}{N} \sum^N_{i=1} (\log(y_i+1) - \log(\hat{y}_i+1))^2}
$$

R Squared는 **분산을 기반으로 예측 성능을 평가하는 지표**를 말한다. 정답값의 분산 대비 예측값의 분산 비율을 지표로 하며, 1에 가까울수록 정확도가 높다.

**References**
- [14 Popular Machine Learning Evaluation Metrics - RUBIK'S CODE](https://rubikscode.net/2020/10/19/14-popular-machine-learning-evaluation-metrics/)
- [Metrics to Evaluate your Machine Learning Algorithm - towards data science](https://towardsdatascience.com/metrics-to-evaluate-your-machine-learning-algorithm-f10ba6e38234)
- [머신러닝 용어집 - 구글 머신러닝 단기 집중과정](https://developers.google.com/machine-learning/glossary)
- [3. 평가 - 파이썬 머신러닝 완벽 가이드](http://www.yes24.com/Product/Goods/87044746?OzSrank=1)
- [Regression 모델 평가 : MSE, MAE, RMSE, RMSLE, R-Squared - Steadiness](https://steadiness-193.tistory.com/277)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **R² 정의 바로잡기**: 원문은 R² 를 "정답값 분산 대비 예측값 분산의 비율" 이라고 하지만, 일반 정의는 $R^2 = 1 - \frac{\sum_i (y_i - \hat{y}_i)^2}{\sum_i (y_i - \bar{y})^2}$ 다. 분산 비율 $\mathrm{Var}(\hat{y})/\mathrm{Var}(y)$ 가 이것과 같은 것은 절편이 있는 OLS 의 학습 데이터뿐이다. 예를 들어 $\hat{y} = -y$ 나 큰 상수 편향이 있어도 분산 비율은 1 이 될 수 있다. 테스트 데이터에서 R² 는 음수도 될 수 있다(평균만 예측하는 것보다 나쁠 때).
