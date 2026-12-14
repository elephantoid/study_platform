---
id: boost-dl-015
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
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  reasons:
  - '#81 재검수 fail 뒤 카드 전체 정정(fix/mle-codex-fail10)하고 재검수 pass'
  - 남은 P1·P2 3건(반복 1건)은 반영하지 않음
  at: '2026-12-14'
followUps:
- id: boost-dl-015-f1
  order: 1
  promptMd: ReLU의 출력이 항상 $0$ 이상(non-zero-centered)일 때 다음 선형층 $z = w^\top a + b$의 가중치 업데이트가 왜 지그재그(zig-zag) 형태로 느려지는지 편미분 수식으로 설명하세요. 그리고 단일 샘플 SGD 대신 미니배치 SGD를 쓰면 이 현상이 완전히 사라지는지, 아니면 어떤 문제가 남는지 분석하세요.
  hintKo: 단일 샘플 기울기 벡터의 각 성분이 공유하는 부호 조건과, 미니배치 평균 시 공분산(2차 모멘트) 행렬의 고유값 구조를 구분해 보세요.
  rubricKeywords:
  - 단일 샘플 기울기 dL/dw_i = delta * a_i로 a_i>0 인 성분은 모두 delta 와 같은 부호(a_i=0 이면 0)
  - 한 스텝에 혼합 부호 방향으로 갈 수 없어 지그재그 이동을 유발할 수 있음
  - 미니배치에서는 샘플별 delta 부호가 섞여 혼합 부호 업데이트 가능
  - 평균이 0 이 아니면 2차 모멘트에 랭크 1 항 추가, 평균이 크면 조건수 악화 쉬움(방향·공분산에 따라 다름)
  - BatchNorm·LayerNorm이나 ELU·GELU 등으로 평균 편향 완화
  modelAnswerKo: '다음 선형층의 출력이 $z = w^\top a + b$이고 상류 기울기가 $\delta = \frac{\partial L}{\partial z}$일 때, 단일 샘플에 대한 가중치 기울기는 $\frac{\partial L}{\partial w_i} = \delta \cdot a_i$입니다. ReLU 출력은 모든 차원에서 $a_i \ge 0$이므로 기울기 벡터 $\nabla_w L$에서 $a_i>0$인 성분은 모두 $\delta$와 같은 부호이고 $a_i=0$인 성분은 0 입니다. 즉 2차원 가중치 공간에서 한 스텝의 이동 방향이 제1사분면(모두 증가)이나 제3사분면(모두 감소), 또는 그 경계인 좌표축으로 제한됩니다. 최적해로 가는 방향이 한 가중치는 키우고 다른 가중치는 줄여야 하는 방향(제2·4사분면)이라면 직선으로 가지 못하고 지그재그로 움직여 느리게 수렴하기 쉽습니다.


    미니배치 SGD에서는 $\nabla_w L = \frac{1}{B}\sum_{k=1}^B \delta^{(k)} a^{(k)}$로 합산되므로, 배치 안의 샘플마다 $\delta^{(k)}$의 부호가 다르면 최종 기울기 성분들이 서로 다른 부호를 가질 수 있습니다. 따라서 단일 샘플에서의 절대적 사분면 제약은 완화됩니다. 그러나 활성화 평균 $\mu = \mathbb{E}[a]$가 $0$이 아니면 입력의 2차 모멘트 행렬 $\mathbb{E}[aa^\top] = \Sigma + \mu\mu^\top$에 평균 방향의 랭크 1 항이 더해집니다(편향을 고정한 선형 최소제곱의 헤시안이 이 행렬입니다). 평균이 크면 이 방향의 고유값이 커져 조건수가 나빠지기 쉽지만, 조건수의 변화는 평균 방향과 공분산 고유값에 달려 있습니다. 이로 인해 여전히 최적화 효율이 떨어지므로 실무에서는 BatchNorm·LayerNorm으로 활성화를 재중심화하거나 음수 출력이 있는 활성화 함수를 함께 사용합니다.'
  maxScore: 10
- id: boost-dl-015-f2
  order: 2
  promptMd: '"ReLU에서 한 뉴런이 죽으면 그 이후 층의 모든 뉴런도 죽고, 초기에 작은 양수 편향($b=0.01$)을 두면 입력이 모두 양수가 되어 죽은 뉴런 문제가 해결된다"는 설명의 오류 두 가지를 바로잡으세요. 또한 입력 $x \in [0, 1]^d$, 초기 $w=0, b=0.01$인 뉴런에 상류 기울기 $\delta=+10$, 학습률 $\eta=0.1$이 1스텝 적용될 때 실제로 어떤 일이 일어나는지 수치로 보이세요.'
  hintKo: 하류 뉴런이 같은 층의 여러 뉴런 출력을 합산한다는 점과, 1스텝 업데이트 후 편향과 가중치의 부호가 어떻게 바뀌는지 계산하세요.
  rubricKeywords:
  - 한 뉴런이 죽는다고 하류 뉴런이 반드시 죽지는 않음(다른 활성 뉴런의 기여에 달림)
  - 작은 양수 편향 0.01은 모든 활성화 전 값을 양수로 보장하지 못함
  - 1스텝 후 b = -0.99이고 w <= 0이 되어 모든 입력에서 z <= -0.99
  - 데이터 전체에서 ReLU 미분이 0이 되어 해당 뉴런의 입력 가중치 업데이트 중단
  - 적정 학습률·워밍업·기울기 클리핑·Leaky ReLU나 정규화로 완화
  modelAnswerKo: '첫째, 한 뉴런이 죽더라도 그 이후 층의 뉴런까지 모두 죽는 것은 아닙니다. 다음 층의 뉴런은 현재 층의 수많은 뉴런 출력을 가중합으로 받으므로, 같은 층에 살아 있는 다른 뉴런들이 있으면 한 뉴런의 사망이 하류 뉴런의 사망을 강제하지는 않습니다(실제로 신호와 기울기가 0 이 아닌지는 연결 가중치, 하류 활성화, 상류 기울기에 달려 있습니다). 죽는 것은 해당 뉴런 자체와 그 뉴런으로 들어오는 가중치·편향, 그리고 출력이 0 이라 데이터 기울기가 0 이 되는 나가는 가중치의 업데이트이며(단, 한 층 전체가 죽으면 이전 층으로의 기울기가 끊깁니다), 이전 층의 출력 분포가 학습 중 바뀌어 $w^\top x + b > 0$이 되면 드물게 되살아날 수도 있습니다. 둘째, $b=0.01$을 더해도 $w^\top x < -0.01$이면 활성화 전 값은 여전히 음수이므로 모든 입력이 양수가 되지 않으며, 초기 활성 비율을 약간 높일 뿐 근본 해결책이 아닙니다.


    주어진 수치 사례에서 첫 스텝의 활성화 전 값은 $z = 0^\top x + 0.01 = 0.01 > 0$이므로 ReLU를 통과해 기울기 $\delta = +10$이 그대로 전달됩니다. 경사하강법 1스텝 후 편향은 $b_{\text{new}} = 0.01 - 0.1 \times 10 = -0.99$가 되고, 각 가중치도 $w_{\text{new}, j} = 0 - 0.1 \times 10 x_j = -x_j \le 0$으로 갱신됩니다. 그 결과 모든 입력 $x \in [0, 1]^d$에 대해 $z_{\text{new}} = w_{\text{new}}^\top x + b_{\text{new}} \le -0.99 < 0$이 되어 ReLU 출력과 미분값이 데이터 전체에서 $0$으로 고정됩니다. 이처럼 큰 학습률이나 기울기 스파이크 한 번으로 뉴런이 죽을 수 있으므로, 적절한 학습률과 워밍업, 기울기 클리핑, 정규화 층, 또는 음수 입력에서도 기울기가 구간 전체에 걸쳐 0 으로 고정되지 않는 Leaky ReLU·GELU 계열이 실질적 대책입니다.'
  maxScore: 10
- id: boost-dl-015-f3
  order: 3
  promptMd: 최근 대규모 Transformer·LLM의 FFN에서는 표준 ReLU 대신 GELU나 SiLU 기반 SwiGLU를 주로 쓰지만, 온디바이스 추론이나 스파스 가속 환경에서는 여전히 ReLU 계열을 검토합니다. 두 선택지를 최적화 특성, SwiGLU의 은닉 차원($d$ 대비 파라미터 수 매칭), 그리고 하드웨어 추론·양자화 비용 관점에서 비교하세요.
  hintKo: 0 근방의 미분 가능성과 비단조 음수 영역, 2개 행렬 FFN과 3개 행렬 SwiGLU의 파라미터 균형, 그리고 활성화 희소성과 초월함수 연산 비용을 비교하세요.
  rubricKeywords:
  - GELU·SiLU는 전 구간 매끄럽고 0 바로 왼쪽에서도 기울기가 0 이 아니어서 학습 안정성 우수
  - SwiGLU는 3개 투영 행렬을 써 파라미터 매칭 시 은닉 차원을 8d/3으로 축소
  - ReLU는 max(0, x) 비교 연산만으로 양자화·엣지 NPU 구현이 단순
  - ReLU의 정확한 0 출력은 활성화 희소성을 활용한 연산·메모리 절감 가능
  - GELU·SiLU는 exp·erf 근사나 룩업테이블 비용과 비희소 활성화가 단점
  modelAnswerKo: 'GELU($x\Phi(x)$)와 SiLU($x\sigma(x)$)는 $x=0$에서 꺾임이 없는 매끄러운 함수이며, 음수 영역 초반에 $0$이 아닌 작은 기울기를 남겨 죽은 뉴런 문제를 완화하고 깊은 Transformer에서 더 안정적인 수렴과 낮은 손실을 보이는 경향이 있습니다. 특히 SwiGLU는 게이트 연산 $\operatorname{SiLU}(xW_1) \odot (xW_2)$ 뒤에 출력 투영 $W_3$를 두어 투영 행렬이 3개가 됩니다. 표준 ReLU FFN이 은닉 차원 $4d$에서 $2 \times d \times 4d = 8d^2$개의 파라미터를 쓸 때, SwiGLU는 (편향을 빼고) 파라미터 수와 행렬곱 FLOPs를 맞추기 위해 은닉 차원을 $\frac{2}{3} \times 4d = \frac{8}{3}d$로 줄여 $3 \times d \times \frac{8}{3}d = 8d^2$로 설계합니다.


    반면 추론 하드웨어와 저비트 양자화 환경에서는 ReLU의 장점이 여전히 큽니다. ReLU는 단순 비교 연산 $\max(0, x)$뿐이어서 INT8·INT4 양자화 파이프라인이나 저전력 NPU에서 추가 비용이 거의 없지만, GELU·SiLU는 $\exp$·$\operatorname{erf}$·$\tanh$ 근사나 룩업테이블(LUT) 연산이 필요해 엣지 기기에서 지연과 회로 면적 부담이 커집니다. 또한 ReLU는 음수 활성화를 정확히 $0$으로 만들어 높은 활성화 희소성(activation sparsity)을 유도하므로, 희소 커널이나 메모리 대역폭이 병목인 추론 환경에서 불필요한 가중치 로드와 곱셈-누적 연산을 건너뛰는 최적화에 유리합니다.'
  maxScore: 10
---

## 문제

ReLU의 문제점은?

## 해설

ReLU의 가장 큰 문제점은 바로 <strong>죽은 뉴런(Dead Neurons)</strong>이다. ReLU는 결과값이 음수인 경우 모두 0으로 취급하는데, back propagation시 기울기에 0이 곱해져 해당 부분의 뉴런은 죽고 그 이후의 뉴런 모두 죽게 된다. 이를 해결한 Leaky ReLU는 값이 음수일 때 조금의 음의 기울기를 갖도록 하여 뉴런이 조금이라도 기울기를 갖도록 한다. 또 다른 방법으로는 입력값에 아주 조금의 편향(bias)를 주어 ReLU를 왼쪽으로 조금 이동시키는 방법이 있다. 이렇게 되면 입력값은 모두 양수이므로 뉴런이 모두 활성화가 되어 뉴런이 죽지 않는다. 관련 내용은 [CS231n 6강 16:45](https://youtu.be/wEoyxE0GP2M?t=1005)를 참고!

두 번째 문제는 <strong>편향 이동(Bias Shift)</strong>이다. ReLU는 항상 0이상의 값을 출력하기 때문에 활성화값의 평균이 0보다 커 zero-centered하지 않다. 활성화값이 zero-centered되지 않으면 가중치 업데이트가 동일한 방향으로만 업데이트가 돼서 학습 속도가 느려질 수가 있다. 관련 내용은 [CS231n 6강 8:46](https://youtu.be/wEoyxE0GP2M?t=526)을 참고!

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/selu-elu.png)

이를 해결하기 위해 배치 정규화(Batch Normalization)을 사용하거나 zero-centered된 ELU, SeLU와 같은 활성화 함수를 사용한다.

**References**
- [Neural Network - Machine Learning Blog](https://nmhkahn.github.io/NN)
- [What are the disadvantages of using the ReLu when using Neural Networks? - Quora](https://www.quora.com/What-are-the-disadvantages-of-using-the-ReLu-when-using-Neural-Networks)
- [05-1. 심층 신경망 학습 - 활성화 함수, 가중치 초기화 EXCELSIOR](https://excelsior-cjh.tistory.com/177)
- [computer-vision-study-2020s/week3/week3.md - CoodingPenguin/computer-vision-study-2020s](https://github.com/CoodingPenguin/computer-vision-study-2020s/blob/master/week3/week3.md#lecture-6)
- [Activation Functions in Neural Networks - Kshitij Khurana](https://medium.com/@kshitijkhurana3010/activation-functions-in-neural-networks-ed88c56b611b)
- [A Gentle Introduction to the Rectified Linear Unit (ReLU)](https://machinelearningmastery.com/rectified-linear-activation-function-for-deep-learning-neural-networks/)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 바로잡기**: Leaky ReLU 는 음수 입력에서 "음의 기울기" 가 아니라 작은 양의 기울기 $\alpha$(예: 0.01)를 가진다. 출력 $\alpha x$ 가 음수일 뿐이다.
- ELU 는 음수 출력을 허용해 활성화 평균을 0 에 가깝게 만들 수 있지만 평균 0 을 보장하지는 않는다. SELU 의 평균 0·분산 1 은 특정 초기화와 네트워크 가정 아래의 고정점이다.
