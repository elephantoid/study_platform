---
id: boost-dl-005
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
  - '#82 의 Codex 재검수 P0 잔존으로 숨겼다가, 지적 문장을 카드 전체에서 정정(fix/mle-p0-unhide)한 뒤 재검수 pass'
  - 남은 P1·P2 2건은 반영하지 않음
  at: '2026-12-14'
followUps:
- id: boost-dl-005-f1
  order: 1
  promptMd: 시그모이드 출력이 zero-centered가 아닐 때 가중치 업데이트가 지그재그로 움직일 수 있는 이유를 역전파 기울기 수식으로 설명하고, ReLU 계열에서 Xavier 초기화 대신 He 초기화를 써야 하는 이유를 분산 보존 관점에서 도출하세요.
  hintKo: 가중치 기울기에서 이전 층 활성화 값의 부호가 하는 역할과, ReLU가 음수 영역을 0으로 만들 때 2차 모멘트가 절반이 되는 점을 수식으로 보세요.
  rubricKeywords:
  - 가중치 기울기가 상류 기울기와 양수 입력의 곱으로 동부호
  - 단일 샘플 업데이트가 같은 부호 방향으로 제한돼, 혼합 부호 이동이 필요하면 지그재그 유발 가능
  - ReLU는 음수 절반을 잘라 출력 2차 모멘트를 절반으로 축소
  - 층 폭이 같을 때 Xavier는 층마다 분산을 절반씩 줄여 2의 -L제곱으로 소실
  - He 초기화는 분산 2/n_in으로 순전파 분산 보존(역전파 보존은 2/n_out, 폭이 같으면 일치)
  modelAnswerKo: '한 뉴런의 선형 결합 $z = \mathbf{w}^\top \mathbf{a} + b$에서 이전 층 활성화 함수가 시그모이드라면 모든 입력 원소 $a_i > 0$입니다. 역전파 시 각 가중치의 기울기는 $\partial \mathcal{L}/\partial w_i = (\partial \mathcal{L}/\partial z) a_i$이므로 단일 샘플에 대해 모든 $w_i$의 기울기 부호가 상류 기울기 $\partial \mathcal{L}/\partial z$의 부호와 완전히 같아집니다. 따라서 최적 가중치로 가려면 어떤 가중치는 키우고 다른 가중치는 줄여야 할 때도 모든 좌표가 동시에 증가하거나 동시에 감소하는 방향으로만 이동할 수 있어, 2차원 기준 1·3사분면 방향을 번갈아 밟는 지그재그 경로가 생기기 쉽고 그만큼 수렴이 느려질 수 있습니다. 미니배치 평균이 이를 일부 완화하지만 입력이 모두 양수인 편향은 여전히 남습니다.


    초기화 관점에서 $z = \sum_{i=1}^{n_{\mathrm{in}}} w_i x_i$이고 가중치 평균이 0이며 독립일 때, 이전 층의 선형 출력 $z_{\mathrm{prev}}$가 0 중심 대칭 분포라면 ReLU 출력 $x=\max(0, z_{\mathrm{prev}})$는 음수 절반을 0으로 잘라내 $\mathbb{E}[x^2] = \frac{1}{2}\operatorname{Var}(z_{\mathrm{prev}})$가 됩니다. 그러면 $\operatorname{Var}(z) = n_{\mathrm{in}}\operatorname{Var}(w)\mathbb{E}[x^2] = \frac{1}{2} n_{\mathrm{in}}\operatorname{Var}(w)\operatorname{Var}(z_{\mathrm{prev}})$입니다. 층 폭이 모두 같을 때 선형·tanh 기준의 Xavier 초기화($\operatorname{Var}(w) \approx 1/n_{\mathrm{in}}$)를 ReLU에 쓰면 층을 지날 때마다 분산이 절반으로 줄어 $L$층 뒤 $2^{-L}$로 신호가 소실됩니다. 반면 He 초기화는 $\operatorname{Var}(w)=2/n_{\mathrm{in}}$으로 설정해 계수 $1/2$을 상쇄함으로써 깊은 망에서도 순전파 분산을 유지합니다. 역전파 기울기 분산을 보존하는 값은 $2/n_{\mathrm{out}}$이고, 입출력 폭이 같으면 두 조건이 일치합니다.'
  maxScore: 10
- id: boost-dl-005-f2
  order: 2
  promptMd: 학습률이 너무 크거나 큰 음수 편향이 들어갔을 때 발생하는 'Dead ReLU' 현상이 왜 한 번 발생하면 스스로 복구되기 어려운지 설명하고, 이를 완화하기 위한 기법들과 현대 트랜스포머가 ReLU 대신 GELU나 SiLU(Swish)를 널리 채택한 이유를 비교하세요.
  hintKo: 모든 훈련 샘플에서 선형 출력이 음수일 때 가중치와 편향의 기울기를 확인하고, 0 근처의 매끄러움과 음수 영역 기울기를 중심으로 GELU·SiLU와 비교하세요.
  rubricKeywords:
  - 모든 입력에서 음수면 출력과 도함수가 0이라 기울기 소실
  - 데이터 기울기가 0 이라 가중치·편향 업데이트가 멈춰 자발적 복구가 어려움(모멘텀·가중치 감쇠·입력 분포 변화는 예외)
  - 학습률 워밍업·He 초기화·정규화 층·Leaky 변형으로 완화
  - GELU·SiLU는 0 근처가 매끄럽고 음수 영역에도 비영 기울기 제공
  - 입력 의존적 게이팅 특성으로 트랜스포머 최적화 안정성 향상
  modelAnswerKo: '큰 기울기 업데이트로 가중치나 편향이 크게 음수로 밀려 모든 훈련 입력 $\mathbf{x}$에 대해 $z=\mathbf{w}^\top \mathbf{x}+b < 0$이 되면, ReLU 출력 $f(z)=0$과 도함수 $f''(z)=0$이 동시에 0이 됩니다($z=0$ 에서는 미분이 정의되지 않고, 프레임워크는 보통 0 을 씁니다). 그러면 해당 뉴런으로 흐르는 가중치와 편향의 기울기가 매 스텝 정확히 0이 되어 모멘텀이 없는 경사하강법이라면 더 이상 파라미터가 갱신되지 않으므로, 이전 층 분포가 크게 바뀌거나 가중치 감쇠·모멘텀 버퍼에 남은 이전 기울기가 작용하지 않는 한 자발적으로 살아나기 어렵습니다. 이를 완화하기 위해 He 초기화, 초기 학습률 워밍업과 적절한 학습률 제한, 활성화 앞단의 BatchNorm·LayerNorm 배치, 그리고 음수 입력에서도 기울기가 0 으로 고정되지 않는 Leaky ReLU·ELU(음수 구간 도함수가 양수)나 PReLU(음수 구간 기울기를 학습, 부호 제약은 없음) 등을 활용합니다.


    현대 트랜스포머와 LLM에서 표준 ReLU보다 $\operatorname{GELU}(x)=x\Phi(x)$나 $\operatorname{SiLU}(x)=x\sigma(x)$가 널리 쓰이는 이유는 크게 두 가지입니다. 첫째, 0에서 꺾이지 않고 전 구간에서 매끄럽게 미분 가능하며 적당한 음수 영역에서도 0이 아닌 기울기를 유지해 Dead ReLU 위험을 줄이고 대규모 사전학습의 최적화 안정성을 높입니다. 둘째, 입력 크기 자체로 통과 비율을 조절하는 부드러운 자기 게이팅 특성을 가져 표현력이 우수합니다. 다만 최근 추론 효율화 연구에서는 ReLU의 높은 활성화 희소성을 다시 활용하려는 시도도 있어, 학습 품질과 추론 효율 사이의 트레이드오프로 이해하는 것이 정확합니다.'
  maxScore: 10
- id: boost-dl-005-f3
  order: 3
  promptMd: 은닉 차원 $d_{\mathrm{model}}=4096$인 트랜스포머 FFN에서 기존 ReLU 기반 2-행렬 구조($d_{\mathrm{ff}}=4 d_{\mathrm{model}}$)를 SwiGLU 기반 3-행렬 게이팅 구조로 바꿀 때, 파라미터 수를 거의 같게 유지하려면 중간 차원 $d_{\mathrm{ff}}'$를 얼마로 줄여야 하는지 계산하고, 학습 품질과 추론 메모리·하드웨어 효율 간의 트레이드오프를 설명하세요.
  hintKo: 행렬 개수가 2개에서 3개로 늘어난 비율로 중간 차원을 역산하고, 추론 시 활성화 희소성·커널 융합·양자화 비용을 함께 비교하세요.
  rubricKeywords:
  - 행렬이 2개에서 3개로 늘어 중간 차원을 2/3로 축소
  - 이론값 약 10923을 텐서코어 정렬 배수인 10880이나 11008로 반올림
  - 비슷한 예산의 T5 실험에서 SwiGLU 가 ReLU·GELU 보다 퍼플렉시티·다운스트림 평균이 좋았음(게이팅만의 인과는 아님)
  - SiLU·게이팅 연산은 커널 융합 없으면 메모리 대역폭 부담
  - ReLU는 정확한 0 희소성과 단순 양자화로 엣지 추론에 유리
  modelAnswerKo: '편향 없는 표준 2-행렬 FFN의 파라미터 수는 $2 d_{\mathrm{model}} d_{\mathrm{ff}}$이며, $d_{\mathrm{model}}=4096$, $d_{\mathrm{ff}}=4 d_{\mathrm{model}}=16{,}384$일 때 $134{,}217{,}728$개(약 1.34억 개)입니다. 반면 $\operatorname{SwiGLU}(x)=(\operatorname{SiLU}(x\mathbf{W}_1) \odot x\mathbf{W}_2)\mathbf{W}_3$는 게이트·업·다운 세 행렬을 쓰므로 파라미터 수가 $3 d_{\mathrm{model}} d_{\mathrm{ff}}''$입니다. 편향을 뺀 투영 가중치 수와 행렬곱 FLOPs를 맞추려면(SiLU 와 원소별 곱은 별도) $3 d_{\mathrm{ff}}'' = 2 d_{\mathrm{ff}}$, 즉 $d_{\mathrm{ff}}'' = \frac{2}{3} d_{\mathrm{ff}} = \frac{8}{3} d_{\mathrm{model}}$이어야 합니다. $d_{\mathrm{model}}=4096$을 대입하면 $32{,}768 / 3 \approx 10{,}922.67$이며, 실무에서는 GPU 텐서코어 정렬 효율을 위해 128이나 256의 배수인 10,880 또는 11,008 등으로 반올림해 설정합니다. 이 경우 파라미터 수는 각각 133,693,440개와 135,266,304개로 기준값 134,217,728개와 조금 다릅니다.


    Shazeer(2020)의 비슷한 예산의 T5 실험에서 원소별 곱셈 게이팅을 쓰는 SwiGLU는 ReLU·GELU FFN보다 사전학습 퍼플렉시티가 낮고 다운스트림 평균 점수도 높았습니다(과제별로는 ReLU·GELU 가 나은 경우도 있고, 이 실험이 게이팅만의 인과 효과나 다른 설정에서의 개선을 확립한 것은 아닙니다). 그러나 추론 측면에서는 두 입력 투영 결과를 동시에 유지해야 하고 SiLU의 지수 연산과 원소별 곱셈이 추가되므로, `gate`·`up` 행렬 병합과 커널 융합(fused kernel)이 없으면 메모리 대역폭 병목이 생깁니다. 반대로 ReLU는 출력에 정확한 0이 매우 많아 희소 행렬 추론으로 가중치 읽기를 건너뛰기 쉽고 비음수 구간만 다루어 저비트 양자화 및 엣지 하드웨어 구현이 단순하다는 장점이 있습니다.'
  maxScore: 10
---

## 문제

알고있는 Activation Function에 대해 알려주세요. (Sigmoid, ReLU, LeakyReLU, Tanh 등)

## 해설

> **Sigmoid**

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/sigmoid.png)

sigmoid 함수는 $s(z) = \frac{1}{1 + e^{-z}}$로, 입력을 0~1 사이의 값으로 바꿔준다.

입력 값이 크거나 작을 때 기울기가 0에 가까워지는 `saturation` 문제가 있다. 이는 `gradient vanishing` 문제를 야기하므로 요즘에는 활성화 함수로서 잘 사용되지 않는다.

또한 값이 `zero-centered` 가 아니기 때문에 입력값의 부호에 그대로 영향을 받으므로 경사하강법 과정에서 정확한 방향으로 가지 못하고 지그재그로 움직이는 문제가 있다. ([12-3 참고](#12-3))

> **Tanh**

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/tanh.png)

tanh 함수는 입력을 -1~1 사이의 값으로 바꿔준다. sigmoid 함수와 마찬가지로 `saturation` 문제가 있다.

**> ReLU**

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/relu.png)

ReLU 함수는 $f(x) = \max(0, x)$으로, 입력이 양수면 그대로, 음수면 0을 출력한다. 계산 효율과 성능에서 뛰어난 성능을 보여 가장 많이 사용되는 활성화 함수이다. 양의 입력에 대해서는 `saturation` 문제가 발생하지 않는다. 음의 입력 값에 대해서는 어떤 업데이트도 되지 않는 `Dead ReLU` 문제가 발생한다.

> **Leaky ReLU**

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/leaky-relu.png)

>

Leaky ReLU는 $f(x) = \max(0.01x, x)$으로, ReLU 와 마찬가지로 좋은 성능을 유지하면서 음수 입력이 0이 아니게 됨에 따라 `Dead ReLU` 문제를 해결하였다.

**References**
- [Activation Functions에 대해 알아보자 - Steve-Lee's Deep Insight](https://deepinsight.tistory.com/113)
- [[신경망] 6. 활성화 함수 (Activation Function) - 분석벌레의 공부방](https://analysisbugs.tistory.com/55)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._
