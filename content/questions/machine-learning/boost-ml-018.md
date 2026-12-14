---
id: boost-ml-018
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
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-14'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - '재검수: 이전 지적(P0 FPR·TPR 정의) 해결 확인'
  at: '2026-12-15'
followUps:
- id: boost-ml-018-f1
  order: 1
  promptMd: 양성이 0.1% 인 사기 탐지에서 ROC AUC 가 0.98 입니다. 이 숫자만 보고 모델이 좋다고 해도 되나요? 무엇을 함께 보겠습니까?
  hintKo: FPR 의 분모가 무엇인지, 음성이 99.9% 일 때 FPR 1% 가 몇 건의 오탐인지 계산해 보세요.
  rubricKeywords:
  - FPR 은 음성 수로 나눠 음성이 많으면 작은 FPR 도 오탐 건수가 많음
  - ROC 는 양성 비율이 바뀌어도 거의 그대로라 불균형에서 낙관적
  - PR 곡선·평균 정밀도(AP) 사용
  - 실제 운영 임계값의 정밀도·재현율
  - 비용(오탐·미탐) 기준 평가
  modelAnswerKo: '안 됩니다. FPR 은 오탐 수를 음성 전체 수로 나눈 값이라, 음성이 99.9% 이면 FPR 1% 라도 오탐 건수가 진짜 사기 건수의 약 10배입니다. ROC 곡선은 양성 비율이 바뀌어도 모양이 거의 그대로라 이런 불균형에서 성능을 낙관적으로 보이게 합니다.


    그래서 정밀도-재현율 곡선과 그 아래 넓이(평균 정밀도)를 함께 봅니다. 정밀도는 양성으로 예측한 것 중 실제 양성 비율이라 오탐이 많으면 바로 떨어집니다. 무작위 모델의 평균 정밀도는 양성 비율(0.001)이라 기준선도 분명합니다. 최종적으로는 운영에서 쓸 임계값에서의 정밀도·재현율과, 오탐·미탐 각각의 비용으로 평가합니다.'
  maxScore: 10
- id: boost-ml-018-f2
  order: 2
  promptMd: 두 모델의 AUC 가 같습니다. 그래도 실제 서비스에서는 한 모델이 확실히 나을 수 있는 경우를 설명하세요.
  hintKo: AUC 는 곡선 전체의 넓이입니다. 서비스가 실제로 쓰는 곡선 부분이 어디인지 생각해 보세요.
  rubricKeywords:
  - 곡선이 교차하면 같은 AUC 라도 구간별 성능이 다름
  - 운영은 낮은 FPR 같은 특정 구간만 사용
  - 부분 AUC(pAUC)나 특정 FPR 에서의 TPR 비교
  - AUC 는 보정을 보지 않아 확률을 쓰는 서비스는 log loss·보정 곡선도
  - 상위 k 만 쓰는 서비스는 precision@k
  modelAnswerKo: 'AUC 는 모든 임계값을 평균한 값이라, 두 ROC 곡선이 교차하면 같은 AUC 라도 구간마다 성능이 다릅니다. 사기 탐지나 검진처럼 오탐 허용치가 작으면 FPR 1% 이하 구간만 쓰므로, 그 구간에서 TPR 이 높은 모델이 낫습니다. 이때는 부분 AUC 나 정해진 FPR 에서의 TPR 로 비교합니다.


    또 AUC 는 점수의 순서만 보므로, 광고 입찰처럼 예측 확률 값 자체를 쓰는 서비스에서는 보정이 잘된 모델이 낫습니다. 이 경우 log loss 와 보정 곡선을 함께 봅니다. 상위 몇 개만 보여 주는 추천이라면 전체 순서보다 상위 k 개의 정밀도가 중요합니다.'
  maxScore: 10
- id: boost-ml-018-f3
  order: 3
  promptMd: 다중 클래스 분류에서 ROC AUC 는 어떻게 계산하나요? 매크로 평균과 마이크로 평균은 어떻게 다른가요?
  hintKo: 각 클래스를 "그 클래스 대 나머지" 이진 문제로 보는 것에서 시작하세요.
  rubricKeywords:
  - one-vs-rest 로 클래스마다 이진 ROC
  - '매크로: 클래스별 AUC 를 같은 가중치로 평균, 소수 클래스 반영'
  - '마이크로: 모든 (샘플, 클래스) 쌍을 모아 하나의 곡선, 다수 클래스가 지배'
  - '가중 평균: 클래스 빈도 가중'
  - one-vs-one 방식도 있음
  modelAnswerKo: 보통 각 클래스를 "그 클래스 대 나머지" 이진 문제로 보고(one-vs-rest) 클래스마다 ROC AUC 를 구한 뒤 평균합니다. 매크로 평균은 클래스별 AUC 를 같은 가중치로 평균하므로 소수 클래스의 성능이 그대로 반영됩니다. 마이크로 평균은 모든 샘플과 클래스 쌍의 점수를 하나로 모아 곡선 하나를 그리므로 샘플이 많은 클래스가 결과를 지배합니다. 클래스 빈도로 가중 평균하는 방법과, 클래스 쌍마다 비교하는 one-vs-one 방식도 있습니다. 소수 클래스가 중요하면 매크로를, 전체 샘플 단위 성능이 중요하면 마이크로를 보고, 어느 쪽을 썼는지 함께 보고합니다.
  maxScore: 10
---

## 문제

ROC 커브에 대해 설명해주실 수 있으신가요?

## 해설

ROC 커브는 **이진분류 모델의 성능**을 나타내는 지표이다.

모델이 참이라고 예측하는 경우는 **FPR** (False Positive Rate, 실제 값이 거짓일 때) 과 **TPR** (True Positive Rate, 실제 값이 참일 때) 두 경우로 나뉜다.  
FPR 과 TPR 을 그래프에서 x 축, y 축으로 동시에 표현한 ROC 커브를 통해 모델이 얼마나 옳은 값을 잘 예측하는지 알 수 있게 된다.

![ROC 커브](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/roc.png)

ROC 커브가 좌상단과 가까운 경우 좋은 모델이라고 판단할 수 있다. 모델이 FPR 은 낮게, TPR 은 높게 예측하기 때문이다.

**References**
- [ROC curve - 공돌이의 수학 정리 노트](https://angeloyeo.github.io/2020/08/05/ROC.html)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **정의 바로잡기**: 원문이 "모델이 참이라고 예측하는 경우" 를 FPR 과 TPR 로 나눈 것은 틀렸다. 예측 양성은 FP(오탐)와 TP(정탐) 두 경우로 나뉜다. ROC 곡선의 두 축은 실제 클래스를 분모로 하는 비율이다: $\mathrm{FPR} = \frac{FP}{FP+TN} = P(\hat{y}=1 \mid y=0)$, $\mathrm{TPR} = \frac{TP}{TP+FN} = P(\hat{y}=1 \mid y=1)$. 예측 양성을 분모로 하면 정밀도와 FDR 이 된다.
- **임계값과 곡선**: 분류기는 점수를 내고, 임계값을 높은 값에서 낮은 값으로 내리며 그때마다 (FPR, TPR) 을 찍은 것이 ROC 곡선이다. 곡선 위 한 점이 임계값 하나다.
- **AUC 의 뜻**: 곡선 아래 넓이는 무작위로 고른 양성 하나와 음성 하나에서 양성의 점수가 더 높을 확률과 같다. 그래서 점수의 순서만 보고, 점수가 확률로 잘 보정되었는지는 보지 않는다.
- **대각선**: 무작위 점수는 대각선(AUC 0.5)이다. 0.5 보다 낮으면 점수 방향이 뒤집힌 것이다.
