---
id: boost-dl-006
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
  - 'P1 followUps[0]: 그룹·시간 누수의 방향이 거꾸로 읽힘(학습↔train-dev 누수). 반영: 소유자 수정(fix/mle-gemini-rest)'
  at: '2026-12-15'
followUps:
- id: boost-dl-006-f1
  order: 1
  promptMd: 학습 손실은 낮은데 검증 손실이 높습니다. 과적합이라고 결론 내리기 전에 학습 곡선에서 무엇을 확인하고, 분포 차이·데이터 누수·라벨 노이즈와는 어떻게 구분하겠습니까?
  hintKo: 학습 데이터 일부를 학습에 쓰지 않은 train-dev 세트로 만들어 비교해 보세요.
  rubricKeywords:
  - 학습 손실도 높으면 과소적합 가능성
  - 동일 분포 train-dev 격차로 일반화 문제 확인
  - train-dev와 검증 격차로 분포·라벨 품질 차이 확인
  - 그룹·시간 단위 분할로 누수 점검
  - 오분류 샘플의 라벨 직접 점검
  modelAnswerKo: '먼저 학습 손실 자체가 충분히 낮은지 봅니다. 학습 손실도 높으면 과소적합이나 최적화 문제일 수 있습니다. 학습 데이터와 같은 분포에서 일부를 떼어 학습에 쓰지 않은 train-dev 세트를 만들고, 학습 대비 train-dev 격차가 크면 같은 분포 안의 일반화 문제라는 증거가 됩니다. 데이터 양을 늘리며 이 격차가 줄어드는지도 확인합니다.


    train-dev는 좋은데 실제 검증 세트만 나쁘면 시간·사용자·수집 경로나 라벨 품질 차이를 의심합니다. 학습 세트와 무작위로 나눈 train-dev 사이에 같은 사용자나 문서가 섞이면 train-dev 손실만 낮게 나와 그룹을 외운 것을 분포 차이로 착각할 수 있으므로, train-dev 도 그룹·시간 단위로 다시 나눠 확인하고, 큰 손실을 내는 샘플을 직접 열어 라벨 오류도 점검합니다. 원인을 구분한 뒤에야 정규화, 데이터 추가, 분포에 맞는 재수집 중 맞는 처방을 고릅니다.'
  maxScore: 10
- id: boost-dl-006-f2
  order: 2
  promptMd: 조기 종료와 하이퍼파라미터 탐색을 같은 검증 세트로 수백 번 반복한 뒤 그 점수를 최종 성능으로 보고하면 왜 문제가 되나요? 어떻게 설계해 피하겠습니까?
  hintKo: 여러 후보 중 최고 점수를 고르는 행위 자체가 측정 잡음을 선택한다는 점을 생각해 보세요.
  rubricKeywords:
  - 검증 세트에 간접 과적합
  - 여러 후보의 최댓값을 고르는 선택 편향
  - 최종 평가에 한 번만 쓰는 테스트 세트
  - 데이터가 적으면 nested cross-validation
  - 시간·그룹 분할과 여러 시드
  modelAnswerKo: '검증 점수에는 표본 잡음이 있습니다. 후보를 많이 시도해 가장 높은 점수를 고르면 실제로 좋은 설정뿐 아니라 우연히 높게 측정된 설정도 선택하므로 점수가 낙관적으로 치우칩니다. 조기 종료도 검증 곡선에서 가장 좋은 시점을 고르는 모델 선택이므로 같은 검증 세트를 최종 평가에 다시 쓸 수 없습니다.


    학습·검증·테스트를 나누고 테스트는 모델과 설정을 모두 확정한 뒤 한 번만 사용합니다. 데이터가 적으면 안쪽 교차검증으로 튜닝하고 바깥쪽 교차검증으로 평가하는 nested CV를 씁니다. 사용자·문서·시간처럼 누수 단위가 있으면 그 단위로 분할하고, 여러 시드에서 차이가 잡음보다 큰지도 확인합니다.'
  maxScore: 10
- id: boost-dl-006-f3
  order: 3
  promptMd: 라벨이 2,000건뿐인 도메인에서 사전학습된 대형 모델을 미세조정합니다. 파라미터가 수억 개인데도 학습 가능한 이유와, 데이터 양에 따라 어느 범위까지 학습할지 설명하세요.
  hintKo: 사전학습 표현을 얼마나 많이 바꿀지와 실제로 학습하는 파라미터 수를 구분하세요.
  rubricKeywords:
  - 사전학습 표현을 재사용해 유효 자유도를 제한
  - 헤드만 학습·일부 층 해제·LoRA를 단계적으로 비교
  - 작은 학습률과 조기 종료
  - 전체 미세조정의 암기·catastrophic forgetting 위험
  - 데이터가 늘면 해제 범위를 확대
  modelAnswerKo: '총 파라미터 수만으로 과적합이 정해지지는 않습니다. 사전학습이 이미 일반적인 표현을 만들었기 때문에 작은 데이터에서는 그 표현을 고정하거나 조금만 바꾸면 유효 자유도가 작습니다. 반대로 모든 가중치를 큰 학습률로 오래 바꾸면 2,000건을 암기하거나 사전학습 지식을 잊을 수 있습니다.


    가장 보수적으로는 표현을 고정하고 출력 헤드만 학습합니다. 그다음 상위 몇 층만 풀거나 LoRA 같은 소수 파라미터 어댑터를 비교합니다. 작은 학습률과 조기 종료를 쓰고, 라벨이 충분히 늘면 해제하는 층을 넓혀 전체 미세조정까지 검증합니다. 데이터가 적을수록 변경 범위를 좁히는 것을 출발점으로 삼되 최종 선택은 독립 검증 성능으로 합니다.'
  maxScore: 10
---

## 문제

오버피팅일 경우 어떻게 대처해야 할까요?

## 해설

> **Early Stopping**

training loss는 계속 낮아지더라도 validation loss는 올라가는 시점을 overfitting으로 간주하여 학습을 종료하는 방법이다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/early-stopping.png)

> **Parameter Norm Penalty / Weight Decay**

비용함수에 제곱을 더하거나($L_2$ Regularization) 절댓값을 더해서($L_1$ Regularization) weight의 크기에 페널티를 부과하는 방법을 말한다.

$$
\text{total cost} = \operatorname{loss}(D ; W) + \frac{\alpha}{2} \lVert W \rVert^2_2
$$

> **Data augmentation**

훈련 데이터의 개수가 적을 때, 데이터에 인위적으로 변화를 주어 훈련 데이터의 수를 늘리는 방법이다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/data-augmentation.png)

> **Noise robustness**

노이즈나 이상치같은 엉뚱한 데이터가 들어와도 흔들리지 않는(robust 한) 모델을 만들기 위해 input data나 weight에 일부러 노이즈를 주는 방법을 말한다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/noise-robustness.png)

> **Label smoothing**

모델이 Ground Truth를 정확하게 예측하지 않아도 되게 만들어 주어 정확하지 않은 학습 데이터셋에 치중되는 경향(overconfident)을 막아주는 방법이다.

> **Dropout**

각 계층 마다 일정 비율의 뉴런을 임의로 정해 drop 시키고 나머지 뉴런만 학습하도록 하는 방법을 말한다. 매 학습마다 drop 되는 뉴런이 달라지기 때문에 서로 다른 모델들을 앙상블 하는 것과 같은 효과가 있다. dropout은 **학습 시에만 적용**하고, 추론 시에는 적용하지 않는다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/dropout.png)

> **Batch normalization**

활성화함수의 활성화값 또는 출력값을 정규화하는 방법이다. 각 hidden layer에서 정규화를 하면서 입력분포가 일정하게 되고, 이에 따라 Learning rate을 크게 설정해도 괜찮아진다. 결과적으로 학습속도가 빨라지는 효과가 있다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/batch-normalization.png)

**References**
- [인공신경망 ( ANN ) #6-3 최적화 : 오버피팅 방지( weight decay, droupout ) / 하이퍼파라미터 최적화 - 엄범](https://umbum.dev/222)
- [딥러닝6. Dropout & Early stopping을 통한 최적화 - 살아가는동안](https://m.blog.naver.com/jeonghj66/222004874975)
- [[딥러닝개념] 딥러닝 효과적으로 학습하기(2) (ft. regularization) - WE GONNA MAKE IT](https://wegonnamakeit.tistory.com/9)
- [[Label Smoothing] 요약 정리 - Computer Vision :)](https://cvml.tistory.com/9)
- [문과생도 이해하는 딥러닝 (10) - 배치 정규화 - 데이터 분석하는 문과생, 싸코](https://sacko.tistory.com/44)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._
