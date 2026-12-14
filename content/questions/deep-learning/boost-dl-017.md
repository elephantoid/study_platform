---
id: boost-dl-017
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
  - 'P2 followUps[0]: 루브릭의 대칭 양의 정부호 전제가 모범답안에 없음. 반영: 소유자 수정(fix/mle-gemini-rest)'
  at: '2026-12-15'
followUps:
- id: boost-dl-017-f1
  order: 1
  promptMd: 대칭 양의 정부호 $H$를 갖는 이차 손실 $L(w)=\tfrac12 w^\top H w$에 경사하강법을 쓸 때 수렴하는 학습률 조건과, 헤시안 조건수가 클 때 느려지는 이유를 설명하세요.
  hintKo: 갱신을 w_next = (I − ηH)w로 쓰고 고유벡터 방향별로 나누세요.
  rubricKeywords:
  - H가 대칭 양의 정부호라는 전제
  - 고유 방향의 수축률 1−ηλ_i
  - 0<η<2/λ_max
  - 조건수 κ=λ_max/λ_min
  - 큰 곡률이 학습률 상한·작은 곡률이 느린 축 결정
  modelAnswerKo: '$H$가 대칭이면 기울기는 $\tfrac12(H+H^\top)w = Hw$이므로 갱신은 $w_{t+1}=(I-\eta H)w_t$이고, 대칭이라 실수 고유값과 직교 고유벡터로 분해할 수 있습니다. 양의 정부호($\lambda_i>0$)여야 모든 방향의 수축 조건 $|1-\eta\lambda_i|<1$ 이 $0<\eta<2/\lambda_{\max}$ 하나로 정리됩니다. 고유값 $\lambda_i$ 방향의 오차는 매 단계 $1-\eta\lambda_i$배가 되고, 모든 방향에서 절댓값이 1보다 작아야 하므로 $0<\eta<2/\lambda_{\max}$가 필요합니다.


    조건수 $\kappa=\lambda_{\max}/\lambda_{\min}$가 크면 큰 곡률 방향 때문에 학습률을 작게 제한해야 하는데 작은 곡률 방향은 그 학습률로 매우 천천히 움직입니다. 그래서 좁고 긴 골짜기에서 지그재그가 생깁니다. 입력 표준화 같은 전처리는 문제에 따라 축별 스케일을 맞춰 조건수를 낮추고 수렴을 빠르게 할 수 있습니다. $H$가 준정부호라 $\lambda_{\min}=0$이면 영공간 성분은 줄지 않고 이 조건수도 유한하지 않습니다.'
  maxScore: 10
- id: boost-dl-017-f2
  order: 2
  promptMd: 학습률 범위 테스트로 최대 학습률 후보를 찾는 절차와, 그 결과를 one-cycle 정책에 쓰는 방법을 설명하세요. 짧은 테스트 결과를 그대로 믿으면 안 되는 이유는 무엇인가요?
  hintKo: 학습률을 지수적으로 올리며 손실이 감소하기 시작하는 지점과 발산 직전 지점을 찾으세요.
  rubricKeywords:
  - 짧은 실행에서 학습률을 지수 증가
  - 손실 감소 구간과 발산 직전으로 범위 결정
  - one-cycle에서 상승 후 하강
  - 테스트 중 가중치·옵티마이저 상태를 버리고 재시작
  - 시드·배치·초기화와 장기 학습 검증
  modelAnswerKo: '짧은 실행에서 매우 작은 학습률부터 시작해 매 step 지수적으로 올리며 손실을 기록합니다. 손실이 뚜렷하게 감소하기 시작한 값과 발산 직전 값을 찾아 학습률 범위를 정합니다. one-cycle은 이 범위에서 학습률을 최대값까지 올렸다가 낮춰, 초반에는 큰 걸음으로 탐색하고 후반에는 미세 조정합니다.


    범위 테스트 도중의 큰 학습률은 가중치와 옵티마이저 상태를 망가뜨릴 수 있으므로 체크포인트를 복원해 본 학습을 새로 시작합니다. 결과는 초기화, 시드, 배치와 짧은 관측 구간에 민감하고 장기 일반화 성능을 보장하지 않습니다. 따라서 후보 범위일 뿐이며 고정된 예산과 독립 검증으로 최종 정책을 비교합니다.'
  maxScore: 10
- id: boost-dl-017-f3
  order: 3
  promptMd: GPU를 늘려 배치를 256에서 2048로 키울 때 SGD 학습률을 어떻게 조정하며, 선형 스케일링 규칙은 언제 깨집니까?
  hintKo: 배치가 8배일 때 한 epoch의 step 수와 기울기 잡음이 어떻게 바뀌는지 보세요.
  rubricKeywords:
  - SGD 선형 스케일링의 출발점은 8배
  - 큰 초기 학습률에는 warmup
  - 임계 배치 크기 이후 step 효율 포화
  - 안정 한계와 일반화 저하
  - 검증으로 최종 조정하고 gradient accumulation과 구분
  modelAnswerKo: 'SGD에서는 배치를 여덟 배 키우면 학습률도 여덟 배 키우는 선형 스케일링을 출발점으로 삼습니다. 작은 배치 여덟 step의 기울기를 비슷한 파라미터에서 합친 것을 큰 배치 한 step으로 근사한다는 직관이며, 큰 초기 학습률은 warmup과 함께 씁니다.


    그러나 배치가 임계 크기를 넘으면 기울기 잡음이 이미 충분히 작아져 배치를 더 키워도 필요한 최적화 step이 줄지 않습니다. 선형 증가한 학습률이 곡률의 안정 한계를 넘거나 큰 배치가 주는 일반화 저하가 나타날 수도 있습니다. 규칙은 초기 후보일 뿐 동일한 학습 예산과 검증 지표로 최종 조정해야 합니다. gradient accumulation은 작은 micro-batch 여러 개로 같은 유효 배치의 한 업데이트를 만들지만, 배치 정규화 통계와 통신 시점은 실제 큰 배치와 다를 수 있습니다.'
  maxScore: 10
---

## 문제

Gradient Descent에 대해서 쉽게 설명한다면?

## 해설

Gradient Descent는 어떤 함수의 극소점을 찾기 위해 gradient 반대 방향으로 이동해 가는 방법이다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/how-to-gradient-descent.png)

딥러닝에서는 Loss function을 최소화시키기 위해 파라미터에 대해 Loss function을 미분하여 그 기울기값(gradient)을 구하고, 경사가 하강하는 방향으로 파라미터 값을 점진적으로 찾기위해 사용된다.

Gradient Descent를 수식으로 표현하면 아래와 같다.

$$
W_{t+1} \leftarrow W_t - \eta g_t
$$

Gradient Descent의 문제점으로는 크게 두 가지가 있다.

첫 번째로 적절한 <strong>step size(learning rate)</strong>가 필요하다. step size가 큰 경우 한 번 이동하는 거리가 커지므로 빠르게 수렴할 수 있다는 장점이 있다. 하지만, step size를 너무 크게 설정해버리면 최소값을 계산하도록 수렴하지 못하고 함수 값이 계속 커지는 방향으로 최적화가 진행될 수 있다.

한편 step size가 너무 작은 경우 발산하지는 않을 수 있지만 최적의 x를 구하는데 소요되는 시간이 오래 걸린다는 단점이 있다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/step-size-problem.png)

두 번째로 **local minima 문제**이다. gradient descent 알고리즘을 시작하는 위치는 매번 랜덤하기 때문에 어떤 경우에는 local minima에 빠져 계속 헤어나오지 못하는 경우도 생긴다. (자세한 내용은 [#14-1. GD가 Local Minima 문제를 피하는 방법은?](#14-1) 참고)

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/local-minima-problem.png)

**References**
- [경사하강법(gradient descent) - 공돌이의 수학정리노트](https://angeloyeo.github.io/2020/08/16/gradient_descent.html)
- [Gradient Descent 탐색 방법 - 다크 프로그래머](https://darkpgmr.tistory.com/133)
