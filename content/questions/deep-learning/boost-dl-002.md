---
id: boost-dl-002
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
  by: claude-code
  model: rule-based/extract_interview@1 + claude-sonnet-5-5
  at: '2026-12-10'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 'P1 해설(원문): 활성화 함수 이름 유래를 ''값을 높이거나 낮춰서''로 설명. 반영: 소유자 수정(fix/mle-gemini-rest)'
  at: '2026-12-15'
followUps:
- id: boost-dl-002-f1
  order: 1
  promptMd: 교차 엔트로피에 label smoothing을 적용하면 타깃과 기울기가 어떻게 바뀌며, 어떤 상황에서 도움이 되거나 해가 될 수 있나요?
  hintKo: 정답 클래스 확률을 1 대신 조금 낮추고 나머지 클래스에 질량을 나눠 준 타깃을 생각하세요.
  rubricKeywords:
  - one-hot 타깃을 (1−ε)y+ε/K로 바꿈
  - 로짓 기울기는 p−y_smooth
  - 과도한 확신과 일부 라벨 노이즈 완화
  - 정확한 확률 보정·증류에는 불리할 수 있음
  - 클래스가 유사하지 않아도 균등 질량을 주는 한계
  modelAnswerKo: '클래스가 $K$개일 때 one-hot 타깃 $y$를 $y_{smooth}=(1-\epsilon)y+\epsilon/K$로 바꿉니다. softmax 교차 엔트로피의 로짓 기울기는 $p-y_{smooth}$가 되어 정답 로짓을 무한히 키우는 압력을 줄입니다. 그 결과 과도한 확신을 완화하고 일부 라벨 오류에 덜 민감해질 수 있습니다.


    반면 실제 사후확률을 정확히 추정하거나 teacher의 미세한 확률 분포를 따라야 하는 증류에서는 타깃을 인위적으로 평평하게 만들어 해가 될 수 있습니다. 모든 오답 클래스에 균등하게 질량을 주므로 클래스 간 유사성을 반영하지 못하는 한계도 있습니다. $\epsilon$은 검증 데이터에서 조정하고 확률을 쓴다면 별도로 캘리브레이션을 확인합니다.'
  maxScore: 10
- id: boost-dl-002-f2
  order: 2
  promptMd: 회귀 타깃에 큰 이상치가 섞여 있을 때 MSE, MAE, Huber loss의 기울기와 최적화 특성을 비교하고 Huber의 임계값을 어떻게 정할지 설명하세요.
  hintKo: 잔차가 커질 때 각 손실의 기울기가 선형으로 커지는지, 일정하게 제한되는지 비교하세요.
  rubricKeywords:
  - MSE 기울기는 잔차에 비례해 이상치 영향이 큼
  - MAE 기울기는 부호만 남아 강건하지만 0에서 미분 불가
  - Huber는 작은 잔차에 이차·큰 잔차에 선형
  - 임계값은 잔차 스케일·검증으로 선택
  - 타깃 스케일이 바뀌면 임계값도 조정
  modelAnswerKo: '잔차를 $r=\hat y-y$라 하면 MSE의 기울기는 $r$에 비례해 큰 이상치 하나가 업데이트를 지배할 수 있습니다. MAE의 기울기는 거의 $\operatorname{sign}(r)$라 이상치 영향이 제한되지만 0에서 미분되지 않고 작은 잔차에서도 기울기 크기가 줄지 않아 최적화가 흔들릴 수 있습니다.


    Huber loss는 $|r|\leq\delta$에서는 이차라 부드럽고, 그 밖에서는 선형이라 기울기를 $\delta$ 수준으로 제한합니다. $\delta$는 정상 잔차의 robust scale(MAD 등)을 출발점으로 삼아 검증 성능과 실제 비용으로 정합니다. 타깃을 표준화하거나 단위가 바뀌면 같은 숫자의 $\delta$는 다른 의미이므로 함께 조정해야 합니다.'
  maxScore: 10
- id: boost-dl-002-f3
  order: 3
  promptMd: 양성이 1:1000인 데이터에서 class weight, focal loss, 재표집을 비교하고, 그렇게 학습한 모델의 출력 확률을 그대로 써도 되는지 설명하세요.
  hintKo: 학습 배치의 사전확률과 실제 서비스의 사전확률이 같은지 보세요.
  rubricKeywords:
  - class weight의 큰 기울기 분산
  - focal loss가 쉬운 샘플 기여를 낮춤
  - 언더샘플링의 정보 손실·오버샘플링의 암기
  - 재가중·재표집 후 보정이 깨질 수 있음
  - 운영 분포 검증에서 임계값·캘리브레이션 확인
  modelAnswerKo: 'class weight는 소수 클래스 손실을 키워 간단하지만 큰 가중치는 기울기 분산을 키울 수 있습니다. focal loss는 잘 맞힌 쉬운 샘플의 기여를 낮춰 어려운 샘플에 집중하지만 $\gamma$를 조정해야 합니다. 언더샘플링은 다수 클래스 정보를 버리고, 오버샘플링은 같은 소수 샘플을 암기할 위험이 있습니다.


    이 방법들은 학습 중 클래스 사전확률이나 목적함수를 바꾸므로 출력이 실제 빈도를 뜻하는 보정된 확률이라고 보장할 수 없습니다. 운영 분포를 대표하는 독립 검증 세트에서 임계값과 캘리브레이션을 확인하고, 필요하면 Platt scaling 같은 보정을 적용합니다. 순위만 필요해도 PR-AUC와 목표 재현율에서의 precision처럼 불균형에 맞는 지표로 비교합니다.'
  maxScore: 10
---

## 문제

Cost Function과 Activation Function은 무엇인가요?

## 해설

> **cost function**

모델은 데이터에 대해 현재 예측을 얼마나 잘하고 있는지 알아야 학습 방향을 어느 방향으로, 얼마나 개선할지 판단할 수 있다.

이 때, 예측 값과 데이터 값의 차이에 대한 함수를 **cost function**(MSE, CrossEntropy 등) 이라고 한다.

**cost function** 을 최소화함으로써 모델을 적절한 표현력을 갖추도록 학습시킬 수 있다.

> **activation function**

데이터를 예측하기 위해 선형 모델을 사용할 수 있다. 하지만 선형 모델의 경우 복잡한 데이터에 대해서는 적절한 예측을 못한다. 따라서 이를 처리하기 위해 **비선형 모델**이 필요하다.

선형 모델을 비선형 모델로 만들어주는 역할을 하는 함수가 바로 활성화 함수 **activation function**(Sigmoid, ReLU 등) 이다.

비선형 함수인 활성화 함수가 선형 함수와 결합됨으로써 선형 모델은 비선형 모델이 된다.

선형 모델은 깊게 쌓을 수 없다. 깊게 쌓아도 하나의 층을 잘 튜닝한 것과 다르지 않기 때문이다.

비선형 모델은 깊게 쌓을 수 있다. 선형으로 만들었다가 비선형으로 만드는 작업을 계속 반복할 수 있기 때문이다. 이로 인해 모델은 복잡한 데이터에 대해 더 표현력이 좋아질 수 있다.

활성화 함수는 입력 값에 대해 더 높게 혹은 더 낮게 만들 수 있기 때문에 활성화 함수라고 불린다.

**References**
- [5. 결과 값을 비교하는 방식(Cost function) - 대소니](https://daeson.tistory.com/166)
- [Activation Functions에 대해 알아보자 - Steve-Lee's Deep Insight](https://deepinsight.tistory.com/113)
- [활성화 함수(activation function)을 사용하는 이유 - 프라이데이](https://ganghee-lee.tistory.com/30)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 바로잡기**: 원문은 "입력 값을 더 높게 혹은 더 낮게 만들 수 있기 때문에 활성화 함수라고 불린다" 고 하지만, 이름은 생물학적 뉴런이 입력 가중합에 반응해 발화(활성화)하는지를 정한다는 데서 왔다. 값을 키우거나 줄이는 것은 선형 스케일링도 하는 일이고, ReLU 처럼 입력을 줄이지 않는 활성화도 있다. 핵심은 비선형성이다.
