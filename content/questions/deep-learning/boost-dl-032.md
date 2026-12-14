---
id: boost-dl-032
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
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-14'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 'P1 followUps[0]: 덜 감쇠되는 것은 ''큰 가중치'' 가 아니라 과거 기울기 제곱이 큰 가중치. 반영: 소유자 수정(fix/mle-gemini-boost-2)'
  - 'P2 followUps[0]: PyTorch AdamW 는 lr·λ 가 곱해져 학습률과 감쇠가 완전히 분리되지 않음. 반영: 소유자 수정(fix/mle-gemini-boost-2)'
  at: '2026-12-14'
followUps:
- id: boost-dl-032-f1
  order: 1
  promptMd: Adam 에 L2 정규화 항을 손실에 더하는 것과 AdamW 의 weight decay 는 어떻게 다른가요? 왜 AdamW 가 표준이 됐나요?
  hintKo: L2 항의 기울기가 Adam 의 적응적 학습률로 나눠지는지 보세요.
  rubricKeywords:
  - SGD 에서는 L2 정규화와 weight decay 가 같음
  - Adam 에서는 L2 기울기도 √v 로 나눠져 기울기가 큰 가중치는 덜 감쇠
  - AdamW 는 감쇠를 적응적 갱신과 분리해 가중치에 직접 적용
  - 일반화 향상·학습률과 감쇠 튜닝 분리
  - 편향·정규화층 파라미터는 보통 감쇠 제외
  modelAnswerKo: '일반 SGD 에서는 손실에 (λ/2)‖w‖² 를 더하는 것과 매 단계 가중치를 조금씩 줄이는 weight decay 가 같습니다. 그런데 Adam 에 L2 항을 더하면 그 기울기 λw 도 다른 기울기와 함께 √v 로 나눠집니다. 과거 기울기 제곱의 평균이 큰 가중치일수록 감쇠가 약해져, 가중치 크기와 무관하게 감쇠 정도가 기울기 이력에 따라 달라지는 비대칭이 생깁니다.


    AdamW 는 감쇠를 적응적 갱신에서 떼어 내 매 단계 가중치에 직접 lr·λ·w 를 빼므로 모든 가중치가 같은 비율로 줄어듭니다. 그 결과 일반화가 좋아지고 학습률과 감쇠 계수의 튜닝이 덜 얽혀 트랜스포머 학습의 표준이 됐습니다. 다만 PyTorch 구현처럼 lr·λ 를 곱하면 학습률을 바꿀 때 실효 감쇠도 함께 바뀝니다. 보통 편향과 정규화층의 파라미터에는 감쇠를 적용하지 않습니다.'
  maxScore: 10
- id: boost-dl-032-f2
  order: 2
  promptMd: 큰 모델을 Adam 으로 학습할 때 학습률 워밍업을 두는 이유는 무엇인가요? 워밍업 뒤에는 학습률을 어떻게 바꾸나요?
  hintKo: 학습 초반에 Adam 의 두 번째 모멘트 v 추정이 얼마나 믿을 만한지 생각해 보세요.
  rubricKeywords:
  - 초반 v 추정이 표본이 적어 불안정해 갱신 크기가 커짐
  - 무작위 초기 상태의 큰 기울기·Post-LN 의 불안정
  - 작은 학습률에서 선형으로 키움
  - 이후 코사인·선형 감쇠 또는 역제곱근
  - 배치 크기를 키우면 학습률과 워밍업도 조정
  modelAnswerKo: '학습 초반에는 Adam 의 두 번째 모멘트 v 가 몇 단계의 기울기로만 추정되어 불안정합니다. 어떤 파라미터의 v 가 우연히 작게 잡히면 갱신이 지나치게 커지고, 무작위 초기 상태라 기울기도 크고 방향도 일정하지 않습니다. 트랜스포머, 특히 Post-LN 구조는 이때 발산하기 쉽습니다. 그래서 처음 수백에서 수천 단계 동안 학습률을 0 근처에서 목표값까지 선형으로 키워, 통계가 안정된 뒤에 큰 학습률을 씁니다.


    워밍업 뒤에는 코사인 감쇠나 선형 감쇠로 학습률을 줄여 끝에 작은 학습률로 미세하게 수렴하게 합니다. 역제곱근 감쇠도 씁니다. 배치 크기를 키우면 보통 학습률을 함께 키우고 워밍업도 늘립니다.'
  maxScore: 10
- id: boost-dl-032-f3
  order: 3
  promptMd: 70억 파라미터 모델을 혼합 정밀도로 Adam 학습할 때 옵티마이저 상태가 차지하는 메모리를 계산하고, 이를 줄이는 방법을 말하세요.
  hintKo: 파라미터마다 저장하는 값(가중치 사본, m, v, 기울기)을 세어 보세요.
  rubricKeywords:
  - fp32 마스터 가중치 4바이트 + m 4 + v 4 = 파라미터당 12바이트
  - bf16 가중치·기울기 각 2바이트를 더하면 약 16바이트
  - 7B × 16B ≈ 112GB, 활성값 별도
  - ZeRO/FSDP 로 상태를 GPU 들에 분할
  - 8비트 옵티마이저·Adafactor, CPU 오프로딩
  modelAnswerKo: '혼합 정밀도 Adam 은 파라미터마다 fp32 마스터 가중치(4바이트), 1차 모멘트 m(4바이트), 2차 모멘트 v(4바이트)를 두어 옵티마이저 관련만 12바이트이고, 계산용 bf16 가중치와 기울기(각 2바이트)를 더하면 약 16바이트입니다. 70억 파라미터면 약 112GB 로, 활성값을 빼고도 80GB GPU 한 장에 들어가지 않습니다.


    줄이는 방법으로는 ZeRO 나 FSDP 로 옵티마이저 상태, 기울기, 가중치를 여러 GPU 에 나눠 저장하는 것이 기본입니다. m 과 v 를 8비트로 양자화한 옵티마이저나, v 를 행·열 통계로 근사하는 Adafactor 로 상태 자체를 줄일 수 있고, 상태를 CPU 메모리로 내리는 오프로딩도 있습니다. 미세조정이라면 LoRA 처럼 학습하는 파라미터 수를 줄이면 옵티마이저 상태도 그만큼 줄어듭니다.'
  maxScore: 10
---

## 문제

SGD, RMSprop, Adam에 대해서 아는대로 설명한다면?

## 해설

> **SGD**

Loss Function을 계산할 때 전체 train set을 사용하는 것을 Batch Gradient Descent 라고 한다. 그러나 이렇게 계산을 할 경우 한번 step을 내딛을 때 전체 데이터에 대해 Loss Function을 계산해야 하므로 너무 많은 계산량이 필요하다.

이를 방지하기 위해 보통은 Stochastic Gradient Descent(SGD)라는 방법을 사용한다. 이 방법에서는 loss function을 계산할 때 전체 데이터(batch) 대신 데이터 한 개 또는 일부 조그마한 데이터의 모음(mini-batch)에 대해서만 loss function을 계산한다.

**데이터 한 개**를 사용하는 경우를 <strong>Stochastic Gradient Descent(SGD)</strong>, <strong>데이터의 일부(mini-batch)</strong>를 사용하는 경우를 <strong>mini-batch Stochastic Gradient Descent(mini-batch SGD)</strong>라고 하지만 **오늘날의 딥러닝에서 일반적으로 통용되는 SGD는 mini-batch SGD이다.**

이 방법은 batch gradient descent 보다 다소 부정확할 수는 있지만, 훨씬 계산 속도가 빠르기 때문에 같은 시간에 더 많은 step을 갈 수 있으며 여러 번 반복할 경우 보통 batch의 결과와 유사한 결과로 수렴한다.

또한, SGD를 사용할 경우 Batch Gradient Descent에서 빠질 local minima에 빠지지 않고 더 좋은 방향으로 수렴할 가능성도 있다.

> **RMSprop**

RMSProp은 딥러닝의 대가 제프리 힌톤이 제안한 방법으로서, Adagrad의 단점을 해결하기 위한 방법이다.

Adagrad의 식에서 gradient의 제곱값을 더해나가면서 구한 $G_t$부분을 합이 아니라 지수평균으로 바꾸어서 대체한 방법이다.

이렇게 대체를 할 경우 Adagrad처럼 $G_t$가 무한정 커지지는 않으면서 최근 변화량의 변수간 상대적인 크기 차이는 유지할 수 있다.

식으로 나타내면 다음과 같다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/rmsprop.png)

> **Adam**

Adam(Adaptive Moment Estimation)은 RMSProp과 Momentum 방식을 합친 것 같은 알고리즘이다.

이 방식에서는 Momentum 방식과 유사하게 지금까지 계산해온 기울기의 지수평균을 저장하며, RMSProp과 유사하게 기울기의 제곱값의 지수평균을 저장한다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/adam.png)

다만, Adam에서는 m과 v가 처음에 0으로 초기화되어 있기 때문에 학습의 초반부에서는 $m_t, v_t$가 0에 가깝게 bias 되어있을 것이라고 판단하여 이를 unbiased 하게 만들어주는 작업을 거친다.

$m_t, v_t$의 식을 ∑ 형태로 펼친 후 양변에 expectation을 씌워서 정리해보면, 다음과 같은 보정을 통해 unbiased 된 expectation을 얻을 수 있다.

이 보정된 expectation들을 가지고 gradient가 들어갈 자리에 $\widehat{m_t}, G_t$가 들어갈 자리에 $\widehat{v_t}$를 넣어 계산을 진행한다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/adam-conclusion.png)

**References**
- [Gradient Descent Optimization Algorithms 정리 - Beomsu Kim's Blog](http://shuuki4.github.io/deep%20learning/2016/05/20/Gradient-Descent-Algorithm-Overview.html)
- [딥러닝 Optimization 함수 정리 - rueki](https://rueki.tistory.com/187)
