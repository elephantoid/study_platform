---
id: boost-dl-035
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
  - 1차 codex 검수 fail(지적 반영, fix/mle-gemini-boost-2) 뒤 재검수 pass
  - 재검수에서 남은 지적 P1·P2 2건(그중 반복 2건)은 코디네이터 지시로 이 PR 에서 반영하지 않음
  at: '2026-12-14'
followUps:
- id: boost-dl-035-f1
  order: 1
  promptMd: 계곡처럼 한 방향은 완만하고 수직 방향은 가파른 손실 곡면에서 모멘텀이 수렴을 빠르게 만드는 원리를 수식으로 설명하세요. 특히 $\gamma = 0.9$일 때 일정한 기울기 $g$가 반복되는 방향과 매 스텝 $+g$, $-g$로 부호가 번갈아 바뀌는 방향에서 정상 상태의 이동 크기 $v_t$가 각각 $\eta g$의 몇 배로 수렴하는지 계산하세요.
  hintKo: 속도 항을 과거 기울기의 지수 가중 합으로 전개해 등비급수의 극한을 구해 보세요.
  rubricKeywords:
  - 과거 기울기의 지수 가중 합으로 누적
  - 일정한 방향은 1/(1-gamma)배로 증폭되어 10배
  - 부호 교대 방향은 1/(1+gamma)배로 감쇠되어 약 0.53배
  - 일정 기울기와 부호 교대 기울기의 정상 상태 응답 비율이 19배(조건수 자체가 19배 개선되는 것은 아님)
  - 일관된 방향 가속과 수직 진동 억제의 동시 달성
  modelAnswerKo: '모멘텀 업데이트 $v_t = \gamma v_{t-1} + \eta g_t$를 $v_0 = 0$에서 전개하면 $v_t = \eta \sum_{k=0}^{t-1} \gamma^k g_{t-k}$로, 과거 기울기의 지수 가중 합이 됩니다. 일정한 기울기 $g$가 반복되는 완만한 방향에서는 등비급수가 수렴해 정상 상태 이동량이 $v_\infty = \frac{\eta g}{1-\gamma}$가 됩니다. $\gamma = 0.9$를 대입하면 $\frac{1}{1-0.9} = 10$이므로 이동 크기는 $\eta g$의 10배로 증폭됩니다.


    반면 가파른 계곡 벽처럼 기울기가 매 스텝 $+g$와 $-g$로 교대하는 방향에서는 정상 상태에서 $v_t = -v_{t-1}$이 성립하므로 $v_t = -\gamma v_t + \eta g_t$, 즉 $|v_\infty| = \frac{\eta g}{1+\gamma}$가 됩니다. $\gamma = 0.9$일 때 $\frac{1}{1.9} = \frac{10}{19} \approx 0.526$으로 $\eta g$의 약 0.53배까지 감쇠합니다. 결과적으로 일관된 방향과 진동 방향의 유효 스텝 비율이 $\frac{1+\gamma}{1-\gamma} = 19$배 벌어져, 조건수가 나쁜 곡면에서도 진동을 줄이면서 빠르게 전진합니다.'
  maxScore: 10
- id: boost-dl-035-f2
  order: 2
  promptMd: 모멘텀 계수 $\gamma$를 $0.9$에서 $0.99$로 올렸는데 학습률 $\eta$를 그대로 두었더니 학습 초기에 손실이 크게 진동하거나 발산했습니다. 이 실패 모드의 원인을 설명하고, 표준 모멘텀의 오버슈팅을 줄이기 위해 네스테로프 가속 경사(NAG)가 기울기를 어디에서 계산하는지 비교하세요.
  hintKo: 정상 상태 유효 스텝 크기 변화와 기울기를 평가하는 위치의 차이에 집중하세요.
  rubricKeywords:
  - gamma 증가 시 유효 스텝 크기 1/(1-gamma)가 10배 급증
  - 과거 관성이 오래 남아 곡률 변화 구간에서 오버슈팅 발생
  - 표준 모멘텀은 현재 위치에서 기울기 계산
  - NAG는 관성으로 미리 이동한 lookahead 위치에서 기울기 계산
  - 감쇠 보정항과 학습률 재조정 또는 워밍업 필요
  modelAnswerKo: '$v_t = \gamma v_{t-1} + \eta g_t$ 형태에서는 $\gamma$가 $0.9$에서 $0.99$로 올라갈 때 일정 방향의 정상 상태 유효 스텝 배수 $\frac{1}{1-\gamma}$가 10배에서 100배로 급증합니다. 학습률 $\eta$를 함께 줄이지 않으면 기울기가 오래 일정한 방향에서는 정상 상태 보폭이 10배 커진 셈이 되어 최솟값을 크게 지나치는 오버슈팅과 오래 이어지는 진동이 생기기 쉽습니다. 다만 이 10배는 정상 상태 배율이라, 발산 조건(1차원 이차함수에서 $0<\eta\lambda<2(1+\gamma)$)을 그대로 10배 좁히는 것은 아닙니다. 또한 과거 기울기가 대략 $\frac{1}{1-\gamma}$ 스텝 동안 강하게 남아 곡면 방향이 바뀌어도 즉시 감속하지 못합니다.


    표준 모멘텀은 현재 위치 $\theta_{t-1}$에서 $\nabla_\theta J(\theta_{t-1})$을 계산한 뒤 기존 관성 $\gamma v_{t-1}$을 그대로 더합니다. 반면 네스테로프 가속 경사(NAG)는 관성으로 한 발 먼저 이동한 예측 위치 $\theta_{t-1} - \gamma v_{t-1}$에서 기울기 $\nabla_\theta J(\theta_{t-1} - \gamma v_{t-1})$을 평가합니다. 최솟값을 넘어가 오르막에 진입할 조짐이 있으면 반대 방향 기울기가 미리 반영되어 제동이 걸리므로 오버슈팅과 진동이 줄어듭니다. 실무에서는 $\gamma$를 높일 때 학습률을 비례 축소하거나 $(1-\gamma)$ 감쇠 계수·초기 워밍업을 병행합니다.'
  maxScore: 10
- id: boost-dl-035-f3
  order: 3
  promptMd: 파라미터 수가 $10^9$개인 모델을 학습할 때 FP32(4바이트) 기준으로 SGD+Momentum과 AdamW의 옵티마이저 상태 메모리를 비교하세요. 메모리가 빠듯하다고 해서 대규모 언어 모델 학습에서 AdamW 대신 SGD+Momentum으로 바꾸면 어떤 문제가 생기며, 실무에서는 어떤 대안을 검토할지 설명하세요.
  hintKo: 옵티마이저가 파라미터당 유지하는 버퍼 수와 층별·토큰별 기울기 스케일 불균형을 함께 생각하세요.
  rubricKeywords:
  - SGD+Momentum은 버퍼 1개로 4GB, AdamW는 버퍼 2개로 8GB
  - 파라미터별 적응 학습률 부재로 기울기 스케일 불균형에 취약
  - 희소 토큰과 트랜스포머 층별 곡률 차이로 수렴 저하
  - 8-bit 옵티마이저나 Adafactor로 상태 메모리 절감
  - ZeRO 또는 FSDP로 옵티마이저 상태 분산 샤딩
  modelAnswerKo: 'FP32 기준 파라미터당 4바이트가 필요하므로 $10^9$개 파라미터 모델에서 1차 모멘텀 버퍼 $v_t$ 하나만 저장하는 SGD+Momentum의 옵티마이저 상태 메모리는 $4 \times 10^9$바이트(4 GB, 약 3.73 GiB)입니다. 반면 1차 모멘트 $m_t$와 2차 모멘트 $v_t$ 두 버퍼를 모두 유지하는 AdamW는 $8 \times 10^9$바이트(8 GB, 약 7.45 GiB)로 정확히 2배의 메모리를 차지합니다.


    그러나 대규모 언어 모델처럼 임베딩 토큰의 출현 빈도가 극도로 불균형하고 어텐션·FFN·정규화 층마다 기울기 크기와 곡률이 크게 다른 구조에서는 단일 전역 학습률을 쓰는 SGD+Momentum이 충분히 튜닝하지 않으면 수렴이 크게 느려지거나 성능이 떨어지기 쉽습니다(배치 크기와 튜닝에 따라 격차가 줄어든다는 보고도 있습니다). AdamW의 파라미터별 정규화 항 $\frac{1}{\sqrt{\hat{v}_t}+\epsilon}$이 희소 피처와 이질적 스케일을 보정하기 때문입니다. 따라서 메모리가 병목이라면 SGD로 단순 회귀하기보다 8-bit Adam, 2차 모멘트를 저랭크 근사하는 Adafactor, 또는 다중 GPU에 옵티마이저 상태를 분할 저장하는 ZeRO·FSDP를 적용하는 편이 실무적으로 유리합니다.'
  maxScore: 10
---

## 문제

모멘텀의 수식을 적어 본다면?

## 해설

Momentum 방식은 말 그대로 Gradient Descent를 통해 이동하는 과정에 일종의 `관성`을 주는 것이다.

현재 Gradient를 통해 이동하는 방향과는 별개로, 과거에 이동했던 방식을 기억하면서 그 방향으로 일정 정도를 추가적으로 이동하는 방식이다.

$$
v_t = \gamma v_{t-1} + \eta\nabla_{\theta}J(\theta)
$$

$$
\theta = \theta - v_t
$$

이 때, $v_t$는 time step t에서의 이동 벡터이며, $\gamma$는 얼마나 momentum을 줄 것인지에 대한 momentum term이다.

**References**
- [Gradient Descent Optimization Algorithms 정리 - Beomsu Kim's Blog](http://shuuki4.github.io/deep%20learning/2016/05/20/Gradient-Descent-Algorithm-Overview.html)
