---
id: boost-ml-010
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
- id: boost-ml-010-f1
  order: 1
  promptMd: 원 카드 해설은 커널 트릭을 저차원 공간을 고차원 공간으로 매핑하는 작업이라고 적었지만 엄밀히는 다릅니다. 커널 트릭이 쌍대(dual) 목적함수에서 실제로 수행하는 계산을 수식으로 설명하고, RBF 커널처럼 무한 차원 공간에 암묵적으로 매핑해도 SVM이 과적합에 쉽게 무너지지 않는 이유를 말하세요.
  hintKo: 쌍대 문제에 사상 함수 $\phi(x)$ 자체가 등장하는지 내적 형태로만 등장하는지 보고, 일반화 오차가 차원 $d$ 대신 무엇에 좌우되는지 떠올려 보세요.
  rubricKeywords:
  - 고차원 벡터를 명시적으로 만들지 않고 입력 공간에서 내적 계산
  - 쌍대 목적함수와 예측식이 커널 함수 K(xi, xj)에만 의존
  - 마진 최대화가 RKHS 노름 최소화로 이어져 복잡도 제어
  - 일반화 오차 상계가 외형 차원보다 마진 폭과 데이터 반경에 의존
  - 표현자 정리와 서포트 벡터 희소성으로 해 공간 제한
  modelAnswerKo: '커널 트릭의 본질은 데이터를 고차원 공간으로 직접 변환하는 것이 아니라, 변환 벡터 $\phi(x)$를 명시적으로 계산하지 않고 입력 공간에서 내적만 대체하는 데 있습니다. 소프트 마진 SVM의 쌍대 목적함수는 $\max_{\alpha} \sum_{i=1}^N \alpha_i - \frac{1}{2}\sum_{i,j} \alpha_i \alpha_j y_i y_j \langle \phi(x_i), \phi(x_j) \rangle$이고 예측 함수도 $f(x) = \sum_{i=1}^N \alpha_i y_i \langle \phi(x_i), \phi(x) \rangle + b$이므로, 모든 연산이 내적에만 의존합니다. 양의 준정부호 커널 $K(x_i, x_j) = \langle \phi(x_i), \phi(x_j) \rangle$를 대입하면 무한 차원 공간에서도 유한한 비용으로 내적을 정확히 얻을 수 있습니다.


    RBF 커널 $K(x, x'') = \exp(-\gamma \|x - x''\|_2^2)$처럼 무한 차원 특징 공간에 대응해도 SVM이 쉽게 무너지지 않는 이유는 마진 $2/\|w\|_2$를 최대화하는 과정이 곧 재생핵 힐베르트 공간(RKHS)에서의 노름 $\|w\|_2^2$를 최소화하는 강한 정규화로 작동하기 때문입니다. 라데마허 복잡도 기반 일반화 상계는 특징 공간의 차원이 아니라 데이터 반경과 마진의 비율에 의해 통제되며, 표현자 정리에 따라 최적해는 훈련 표본 특징 벡터들의 선형 결합이고, 그중 계수가 0 이 아닌 서포트 벡터만 남는 희소성은 SVM 의 KKT 조건에서 나옵니다(모든 표본이 서포트 벡터가 될 수도 있습니다). 소프트 마진의 복잡도 제어는 RKHS 노름과 마진 위반 사이의 절충입니다.'
  maxScore: 10
- id: boost-ml-010-f2
  order: 2
  promptMd: RBF 커널 SVM을 학습할 때 한 피처는 $[0, 10^4]$ 범위이고 나머지는 $[0, 1]$ 범위인 상태에서 표준화 없이 학습했거나, 하이퍼파라미터 $\gamma$와 $C$를 지나치게 크게 잡으면 그람(Gram) 행렬과 결정 경계에 어떤 문제가 생깁니까? 원인과 완화 방법을 설명하세요.
  hintKo: RBF 커널의 지수 항 $-\gamma \|x - x'\|_2^2$에서 거리 제곱이 한 변수에 지배될 때와 $\gamma \to \infty$일 때 행렬 모양을 따져 보세요.
  rubricKeywords:
  - 유클리드 거리 기반이라 큰 스케일 피처가 커널 값을 지배
  - 감마가 지나치게 크면 그람 행렬이 단위행렬에 근사
  - 훈련 점 주변 고립 섬이 생겨 서포트 벡터 급증과 과적합
  - C가 과도하면 마진 위반 페널티가 커져 이상치에 민감
  - 폴드 내 표준화와 로그 스케일 교차검증으로 C와 감마 공동 튜닝
  modelAnswerKo: 'RBF 커널은 유클리드 거리 제곱 $\|x - x''\|_2^2$에 의존하므로, $[0, 10^4]$ 범위의 피처가 최대 $10^8$의 거리 제곱을 만드는 반면 $[0, 1]$ 피처는 최대 $1$만 기여합니다. 결과적으로 큰 스케일 피처 하나가 커널 유사도를 사실상 독점해 나머지 피처의 정보가 묻혀 버립니다. 따라서 훈련 폴드 기준으로 표준화나 최소-최대 스케일링을 반드시 먼저 적용해야 합니다.


    $\gamma$를 지나치게 크게 설정하면 서로 다른 표본 $x_i \ne x_j$에 대해 $\exp(-\gamma \|x_i - x_j\|_2^2) \to 0$이 되어 그람 행렬이 단위행렬 $I$에 가까워집니다. 모든 훈련 점이 서로 거의 직교하게 되면서 각 표본 주변에만 좁은 고립 섬 형태의 결정 경계가 형성되고, 대부분 표본이 서포트 벡터가 되기 쉽고, $C$ 가 크면 훈련 정확도는 $100\%$에 가까워지지만 검증 성능은 크게 떨어지는 과적합이 생기기 쉽습니다. 한편 $C$가 너무 크면 소프트 마진 페널티 $C \sum_i \xi_i$가 과도해져 레이블 노이즈나 이상치까지 억지로 분리하려다 마진이 좁아집니다. 두 파라미터는 상호작용하므로 로그 스케일 그리드에서 교차검증으로 공동 튜닝하고, 서포트 벡터 비율과 훈련-검증 격차를 함께 점검해야 합니다.'
  maxScore: 10
- id: boost-ml-010-f3
  order: 3
  promptMd: 학습 데이터가 $N = 200{,}000$개, 피처가 $d = 100$개이고 온라인 추론 지연 제한이 5ms인 서비스에 RBF 커널 SVM을 적용하려 합니다. 전체 그람 행렬을 float64로 저장할 때 필요한 메모리를 계산하고, 학습·추론 병목 때문에 커널 SVM이 부적합한 이유와 실무 대안을 제시하세요.
  hintKo: $N \times N$ 행렬 원소 수에 8바이트를 곱해 메모리 크기를 구하고, 추론 비용이 서포트 벡터 개수에 비례한다는 점을 함께 보세요.
  rubricKeywords:
  - 그람 행렬 크기가 320GB(약 298GiB)로 메모리 병목 발생
  - 학습 시간 복잡도가 O(N^2)에서 O(N^3) 수준으로 급증
  - 추론 비용이 서포트 벡터 수와 차원 곱에 비례해 지연 초과
  - 랜덤 푸리에 피처나 뉘스트룀 근사 후 선형 모델 학습
  - 정형 데이터라면 GBDT나 경량 MLP로 대체 고려
  modelAnswerKo: '$N = 200{,}000$일 때 전체 그람 행렬의 원소 수는 $N^2 = 4 \times 10^{10}$개입니다. 원소당 $8$바이트(float64)를 곱하면 $3.2 \times 10^{11}$바이트, 즉 약 $320\text{ GB}$(약 $298\text{ GiB}$)의 메모리가 필요해 일반 단일 서버의 주메모리에 올리기 어렵습니다. SMO 같은 솔버가 행 캐싱으로 전체 저장을 피하더라도 학습 시간은 대략 $O(N^2)$에서 $O(N^3)$ 수준으로 늘어나 재학습 주기가 길어집니다. 더욱이 추론 시 $f(x) = \sum_{i \in \text{SV}} \alpha_i y_i K(x_i, x) + b$를 계산하므로 요청당 비용이 $O(N_{\text{SV}} \cdot d)$이며, 노이즈가 있는 대규모 데이터에서는 서포트 벡터 수 $N_{\text{SV}}$가 $N$에 비례해 수만 개 이상으로 불어나 5ms 지연 제약을 맞추기 어렵습니다.


    실무에서는 커널의 비선형 표현이 꼭 필요하다면 랜덤 푸리에 피처(RFF)나 뉘스트룀(Nyström) 근사로 입력을 $D$차원($1{,}000 \sim 5{,}000$ 등) 명시적 특징으로 변환한 뒤 원시 공간 선형 SVM이나 SGD로 학습합니다. 이렇게 하면 변환된 특징으로 선형 SGD를 한 번 도는 비용이 $O(ND)$, 변환 뒤 점수 계산이 데이터 크기 $N$과 무관한 $O(D)$가 됩니다. 여기에 입력당 특징 생성 비용이 더해집니다(밀집 RFF 와 RBF Nyström 의 커널 계산은 $O(dD)$, Nyström 의 정규화 행렬 곱은 $O(D^2)$). 정형 데이터에서 높은 예측력과 5ms 이내 안정적 추론이 목표라면 LightGBM/XGBoost 같은 GBDT나 경량 MLP를 우선 비교하는 것이 일반적입니다.'
  maxScore: 10
---

## 문제

SVM은 왜 반대로 차원을 확장시키는 방식으로 동작할까요? SVM은 왜 좋을까요?

## 해설

SVM(Support Vector Machine)은 데이터가 사상된 공간에서 **경계로 표현**되며, 공간상에 존재하는 **여러 경계 중 가장 큰 폭을 가진 경계를 찾는다.**

![SVM](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/svm.png)

- $B_1$: 결정 경계
- $b_{11}$: plus-plane
- $b_{12}$: minus-plane

SVM의 장단점은 다음과 같다.

| 장점                                              | 단점                                                                  |
| ------------------------------------------------- | --------------------------------------------------------------------- |
| 분류와 회귀에 모두 사용할 수 있다.                | 데이터 전처리와 매개변수 설정에 따라 정확도가 달라질 수 있다.         |
| 신경망 기법에 비해 과적합 정도가 낮다.            | 예측이 어떻게 이루어지는지에 대한 이해와 모델에 대한 해석이 어렵다.   |
| 예측의 정확도가 높다.                             | 대용량 데이터에 대한 모델 구축 시 속도가 느리며,메모리 할당량이 크다. |
| 저차원과 고차원 데이터에 대해서 모두 잘 작동한다. |                                                                       |

> **마진(Margin)**

마진(Margin)은 plus-plane과 minus-plane 사이의 거리를 의미하며, **최적의 결정 경계는 마진을 최대화**한다.

SVM은 선형 분류뿐만 아니라 **비선형 분류**에도 사용되는데, 비선형 분류에서는 입력자료를 다차원 공간상으로 맵핑할 때 <strong>커널 트릭(kernel trick)</strong>을 사용하기도 한다. 원공간(Input Space)의 데이터를 선형분류가 가능한 고차원 공간(Feature Space)으로 매핑한 뒤 두 범주를 분류하는 초평면을 찾는다. (Kernel-SVM)

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/input-space-and-feature-space.png)

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/kernel-svm.png)

> **커널 트릭(Kernel Trick)**

커널 함수를 이용하여 **차원 공간(low dimensional space)을 고차원 공간(high dimensional space)으로 매핑해주는 작업**을 커널트릭이라 한다.

커널 함수의 종류는 다음과 같다.

![커널 함수의 종류](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/2-machine-learning/kernel-function.png)

**References**
- [서포트 벡터 머신 (Support Vector Machine) - ratsgo's blog](https://ratsgo.github.io/machine%20learning/2017/05/23/SVM/)
- [Kernel-SVM - ratsgo's blog](https://ratsgo.github.io/machine%20learning/2017/05/30/SVM3/)
- [Support Vector Machine (SVM)의 개념 - butter_shower](https://butter-shower.tistory.com/7)
- [Support Vector Machine (SVM, 서포트 벡터 머신) - Excelsior-JH](https://excelsior-cjh.tistory.com/66)
- [서포트 벡터 머신(Support Vector Machine) 쉽게 이해하기 - 아무튼 워라벨](http://hleecaster.com/ml-svm-concept/)
- [ADP 필기 올패키지 데이터 분석 전문가](https://search.shopping.naver.com/search/all?where=all&frm=NVSCTAB&query=ADP+%ED%95%84%EA%B8%B0+%EC%98%AC%ED%8C%A8%ED%82%A4%EC%A7%80+%EB%8D%B0%EC%9D%B4%ED%84%B0+%EB%B6%84%EC%84%9D+%EC%A0%84%EB%AC%B8%EA%B0%80)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 보충**: 원문 표는 SVM 이 "신경망 기법에 비해 과적합 정도가 낮다" 고 하지만, 일반적인 순위는 없다. SVM 은 $C$ 와 커널 설정으로 복잡도를 조절하고, 두 모델의 과적합은 데이터와 정규화·학습 설정에 따라 달라진다.
