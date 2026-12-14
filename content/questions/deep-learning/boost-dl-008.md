---
id: boost-dl-008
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
  - 남은 P1·P2 3건(반복 2건)은 반영하지 않음
  at: '2026-12-14'
followUps:
- id: boost-dl-008-f1
  order: 1
  promptMd: ReLU를 쓰는 은닉층이 20개이고 모든 층의 입출력 차원이 $n_{\text{in}} = n_{\text{out}} = 512$인 정규화 없는 MLP에서 Xavier 정규 초기화($\operatorname{Var}(W) = 1/512$)를 쓰면, 첫 은닉층의 활성화 전 값(pre-activation) 대비 20번째 ReLU를 거쳐 다음 선형층으로 나온 출력의 분산이 얼마나 줄어드는지 계산하세요. 또한 모든 가중치를 0이 아닌 같은 상수($0.01$)로, 편향도 모두 같은 값으로 초기화해도 학습이 실패하는 이유를 설명하세요.
  hintKo: 선형 변환과 ReLU가 각각 분산과 2차 모멘트에 곱하는 계수를 구한 뒤 20개 층에 거듭제곱해 보세요.
  rubricKeywords:
  - ReLU는 대칭 입력의 절반을 0으로 만들어 2차 모멘트 절반 축소
  - 분산 보존을 위해 He 초기화는 Var(W) = 2 / n_in 사용
  - Xavier 적용 시 20층 통과 후 분산이 (1/2)^20 약 9.5e-7로 급감
  - 가중치와 편향을 모두 같은 상수로 초기화하면 대칭이 깨지지 않아 같은 층 뉴런이 같은 기울기 수신
  - 뉴런 간 대칭을 깨는 초기화(보통 무작위, 결정적 방법도 가능)가 있어야 서로 다른 특징 학습
  modelAnswerKo: '가중치 $W$가 평균 $0$이고 입력 $x$와 독립일 때 선형 변환 $z = Wx$의 분산은 $\operatorname{Var}(z_i) = n_{\text{in}} \operatorname{Var}(W) \mathbb{E}[x_j^2]$입니다. $\tanh$처럼 원점 대칭이고 기울기가 $1$에 가까운 활성화 함수는 $\mathbb{E}[x_j^2] \approx \operatorname{Var}(z_{\text{prev}})$이므로 Xavier 초기화가 $\operatorname{Var}(W) = \frac{2}{n_{\text{in}} + n_{\text{out}}}$로 순전파와 역전파 분산을 절충합니다. 그러나 ReLU는 $0$ 대칭인 활성화 전 값 $z$의 음수 절반을 $0$으로 잘라내므로 $\mathbb{E}[\operatorname{ReLU}(z)^2] = \frac{1}{2}\operatorname{Var}(z)$가 됩니다. 따라서 분산을 유지하려면 $\operatorname{Var}(W) = \frac{2}{n_{\text{in}}}$인 He 초기화가 필요합니다.


    $n_{\text{in}} = n_{\text{out}} = 512$에서 Xavier 초기화를 쓰면 $\operatorname{Var}(W) = 1/512$이므로, ReLU와 다음 선형층을 한 번 거칠 때마다 분산에 $\frac{1}{2} \cdot 512 \cdot \frac{1}{512} = \frac{1}{2}$이 곱해집니다. 20번째 ReLU 이후 다음 선형층 출력의 분산은 첫 은닉층 대비 $(1/2)^{20} = 1/1{,}048{,}576 \approx 9.54 \times 10^{-7}$배로 급감해 신호와 기울기가 소실됩니다. 한편 모든 가중치를 $0.01$처럼 $0$이 아닌 동일 상수로, 편향도 같은 값으로 초기화하면 같은 층의 모든 뉴런이 동일한 활성화값과 동일한 역전파 기울기를 받고, 갱신도 이 대칭을 그대로 유지하므로 영원히 똑같이 업데이트됩니다(편향이 서로 다르면 첫 순전파부터 달라질 수 있습니다). 대칭성이 깨지지 않아 층의 표현력이 사실상 뉴런 1개 수준으로 붕괴하므로 뉴런 사이의 대칭을 깨는 초기화가 필요하고, 보통 무작위 초기화로 깹니다(항등·Hadamard 행렬을 쓰는 결정적 초기화로 깨는 방법도 있습니다).'
  maxScore: 10
- id: boost-dl-008-f2
  order: 2
  promptMd: He 초기화가 그대로 맞지 않는 두 가지 대표적인 상황을 다루어 보세요. 첫째, 음수 입력 구간의 기울기가 $\alpha$인 Leaky ReLU에서는 분산 공식이 어떻게 바뀌는지 수식으로 보이고, 둘째, $L$개의 잔차 블록($x_{l+1} = x_l + F_l(x_l)$)을 쌓은 심층 잔차 신경망이나 Pre-LN Transformer에서 잔차 경로의 분산이 깊이에 따라 어떻게 변하며 이를 초기화로 어떻게 제어하는지 설명하세요.
  hintKo: Leaky ReLU의 음수 구간 제곱 기댓값을 더하고, 잔차 덧셈이 매 블록마다 분산을 누적시키는 구조를 계산해 보세요.
  rubricKeywords:
  - Leaky ReLU는 2차 모멘트 비율이 (1+alpha^2)/2가 됨
  - Leaky ReLU 분산 보존 공식은 Var(W) = 2 / ((1+alpha^2) n_in)
  - 정규화 없는 잔차망은 매 블록 분산이 2배씩 커져 2^L 폭증 위험
  - Pre-LN 잔차 스트림은 분기 출력 분산 v 가 분기마다 더해져 깊이에 선형 증가(블록당 두 분기면 Var(x_0)+2Lv)
  - 잔차 출력 투영층을 1/sqrt(2L) 축소 또는 0 초기화로 안정화
  modelAnswerKo: '활성화 전 값 $z$가 $0$을 중심으로 대칭일 때 Leaky ReLU($\max(z, \alpha z)$)의 2차 모멘트는 양수 구간 $\frac{1}{2}\operatorname{Var}(z)$와 음수 구간 $\frac{1}{2}\alpha^2 \operatorname{Var}(z)$를 합한 $\frac{1+\alpha^2}{2}\operatorname{Var}(z)$가 됩니다. 따라서 다음 선형층의 분산을 보존하려면 $n_{\text{in}} \operatorname{Var}(W) \cdot \frac{1+\alpha^2}{2} = 1$을 만족해야 하므로 $\operatorname{Var}(W) = \frac{2}{(1+\alpha^2)n_{\text{in}}}$이 됩니다. $\alpha=0$이면 표준 He 초기화($2/n_{\text{in}}$)가, $\alpha=1$이면 선형 층의 LeCun 초기화($1/n_{\text{in}}$)가 자연스럽게 복원됩니다.


    심층 잔차 신경망 $x_{l+1} = x_l + F_l(x_l)$에서는 $x_l$과 $F_l(x_l)$의 상관이 작을 때 $\operatorname{Var}(x_{l+1}) \approx \operatorname{Var}(x_l) + \operatorname{Var}(F_l(x_l))$로 분산이 누적됩니다. 정규화 없이 각 분기가 $\operatorname{Var}(F_l) \approx \operatorname{Var}(x_l)$이 되도록 초기화하면 분산이 매 블록 $2$배씩 커져 $L$개 블록 뒤 $2^L$로 폭증합니다. Pre-LN Transformer처럼 각 분기의 입력을 정규화해도 분기 출력의 분산은 투영 초기화와 분기 연산에 따라 정해지며, 분기 출력 분산이 $v$로 일정하고 스트림·분기 출력끼리의 공분산을 무시할 수 있다면 잔차 스트림의 분산은 분기마다 $v$씩 더해져 깊이에 선형으로 증가합니다(블록당 어텐션·FFN 두 분기면 $\operatorname{Var}(x_0)+2Lv$, 둘 다 1이면 $1+2L$). 이를 막기 위해 각 잔차 분기의 마지막 출력 투영 가중치 표준편차에 $1/\sqrt{2L}$(블록당 2개 서브레이어 기준)을 곱해 줄이하거나, 마지막 정규화 감마·잔차 출력층을 $0$에 가깝게 초기화해 학습 초반 블록이 항등 사상처럼 동작하게 만듭니다.'
  maxScore: 10
- id: boost-dl-008-f3
  order: 3
  promptMd: '"BatchNorm이나 LayerNorm을 쓰면 활성화 분산이 자동으로 맞춰지므로 가중치 초기화는 중요하지 않다"는 주장에 반론하세요. 또한 사전학습 모델에 LoRA 어댑터($\Delta W = BA$)나 불균형 이진 분류 헤드(양성 비율 $1\%$)를 새로 붙여 파인튜닝할 때 초기화를 어떻게 설계해야 하는지 설명하세요.'
  hintKo: 정규화 층을 통과한 역전파 기울기의 크기와 가중치 노름의 관계, 그리고 파인튜닝 0스텝에서의 초기 출력을 생각해 보세요.
  rubricKeywords:
  - BN·LN은 (ε 을 무시하면) 순전파 스케일 불변이고 역전파 기울기는 가중치 노름에 반비례
  - 극단적 초기화는 FP16 오버플로·어텐션 소프트맥스 포화 유발
  - LoRA는 B=0, A는 랜덤 초기화로 시작 시 Delta W=0과 대칭 파괴 동시 달성
  - LoRA에서 A와 B 모두 0이면 양쪽 기울기가 0이 되어 학습 불가
  - 불균형 분류 헤드 편향을 log(p/(1-p))로 초기화해 초기 손실 폭주 방지
  modelAnswerKo: 'BatchNorm이나 LayerNorm이 순전파 활성화의 평균과 분산을 재조정하더라도 초기화는 여전히 학습 안정성에 핵심적입니다. 정규화 층이 학습 모드에서 스케일 불변($f(cW) = f(W)$, $c>0$)이면 역전파 기울기는 반대로 $\|\nabla_W L\| \propto 1/\|W\|$로 스케일되므로, 가중치가 작을수록 유효 학습률이 커져 업데이트가 불안정해지고 너무 크면 학습이 정체됩니다. 다만 활성화 분산이 $\epsilon$ 보다 작아질 만큼 극단적으로 작은 가중치나, 저장한 통계를 쓰는 BN 평가 모드에서는 이 불변성이 성립하지 않습니다. 또한 극단적인 초기 가중치는 FP16/BF16 혼합정밀도에서 즉각적인 오버플로·언더플로를 일으키거나, 어텐션 로짓 $QK^\top/\sqrt{d_k}$ 분산을 키워 소프트맥스를 포화시키고 기울기를 소실시킵니다.


    사전학습 모델 파인튜닝에서는 기존 표현을 초기 스텝의 큰 무작위 손실로 망가뜨리지 않는 것이 중요합니다. LoRA($W + BA$)에서는 $B=0$으로 두고 $A$를 가우시안 등 무작위 분포로 초기화하면 시작 시 $\Delta W = BA = 0$이 되어 사전학습 출력을 보존하면서도, $B$의 기울기는 $\frac{\partial L}{\partial h}(Ax)^\top$처럼 무작위 $A$를 거친 입력에 비례해 $0$이 아니므로 정상적으로 학습이 시작됩니다. 만약 $A$와 $B$를 모두 $0$으로 두면 양쪽 기울기가 모두 $0$이 되어 학습이 진행되지 않습니다. 마찬가지로 양성 비율 $p=0.01$인 분류 헤드를 새로 붙일 때는 출력층 편향을 $\ln\frac{0.01}{0.99} \approx -4.60$으로 초기화해, 새 헤드의 가중치 항이 작은 초기에는 예측 확률을 사전 확률에 맞추면, 첫 에폭의 과도한 손실 스파이크를 막고 수렴을 크게 안정화할 수 있습니다.'
  maxScore: 10
---

## 문제

Weight Initialization 방법에 대해 말해주세요. 그리고 무엇을 많이 사용하나요?

## 해설

딥러닝에서 가중치를 잘 초기화하는 것은 기울기 소실이나 local minima 등의 문제를 야기할 수 있기 때문에 중요하다.

> **LeCun Initialization**

딥러닝의 대가 LeCun 교수님이 제시한 초기화 방법으로 들어오는 노드 수에 대해 정규 분포와 균등 분포를 따르는 방법이 있다.

- **정규 분포를 따르는 방법**

$$
W \sim N(0, \operatorname{Var}(W)), \quad \operatorname{Var}(W) = \frac{1}{n_{\text{in}}}
$$

- **균등 분포를 따르는 방법**

$$
W \sim U(- \sqrt{\frac{3}{n_{\text{in}}}}, + \sqrt{\frac{3}{n_{\text{in}}}})
$$

> **Xavier Initialization**

LeCun 방법과 비슷하지만 들어오는 노드 수와 나가는 노드 수에 의존하고, 적절한 상수값도 발견하여 사용한 방법이다.

- **정규 분포를 따르는 방법**

$$
W \sim N(0, \operatorname{Var}(W)), \quad \operatorname{Var}(W) = \frac{2}{n_{\text{in}} + n_{\text{out}}}
$$

- **균등 분포를 따르는 방법**

$$
W \sim U(- \sqrt{\frac{6}{n_{\text{in}} + n_{\text{out}}}}, + \sqrt{\frac{6}{n_{\text{in}} + n_{\text{out}}}})
$$

sigmoid 나 tanh 함수와는 좋은 결과를 보여주지만 ReLU 함수와 사용할 경우 0에 수렴하는 문제가 발생한다.  
따라서 `sigmoid` 나 `tanh` 함수와 주로 많이 사용한다.

> **He Initialization**

`ReLU` 와 함께 많이 사용되는 방법으로, LeCun 방법과 같지만 상수를 다르게 하였다. 들어오는 노드만 고려한다.

- **정규 분포를 따르는 방법**

$$
W \sim N(0, \operatorname{Var}(W)), \quad \operatorname{Var}(W) = \frac{2}{n_{\text{in}}}
$$

- **균등 분포를 따르는 방법**

$$
W \sim U(- \sqrt{\frac{6}{n_{\text{in}}}}, + \sqrt{\frac{6}{n_{\text{in}}}})
$$

**References**
- [가중치 초기화 (Weight Initialization) - reniew's blog](https://reniew.github.io/13/)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 보충**: 원문은 Xavier 초기화가 sigmoid 와 tanh 에서 좋은 결과를 보인다고 묶지만, Glorot·Bengio(2010)는 로지스틱 sigmoid 가 평균이 양수라 깊은 층을 포화시킨다고 보고했다. Xavier 의 유도는 0 근처 기울기가 1 인 tanh 같은 0 중심 함수를 가정한다.
