---
id: io-mlc-c01
topicId: machine-learning
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- rs
reviewTarget:
  cardId: io-mlc-c02
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-07'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 'P1 followUps[2]: 추론 부담이 작은 이유를 top-k 로 설명(마지막 위치만·역전파 저장 없음이 맞고 어휘 전체 로짓은 필요). 반영: 소유자 수정(fix/mle-gemini-review-2)'
  - 'P2 followUps[0]: logsumexp 인자 생략으로 max 를 두 번 빼는 식으로 읽힘. 반영: 소유자 수정(fix/mle-gemini-review-2)'
  - 'P2 followUps[2]: NCE 와 음성 샘플링을 같은 것으로 병기. 반영: 소유자 수정(fix/mle-gemini-review-2)'
  at: '2026-12-10'
followUps:
- id: io-mlc-c01-f1
  order: 1
  promptMd: softmax 를 구한 뒤 `np.log` 를 씌워 교차 엔트로피를 계산하면 어떤 입력에서 무엇이 잘못되나요? log-softmax 를 직접 계산하면 왜 괜찮나요?
  hintKo: 정답 클래스의 로짓이 다른 클래스보다 100 이상 작을 때 softmax 값이 어떻게 되는지 생각해 보세요.
  rubricKeywords:
  - 정답 확률이 float 하한보다 작아져 0 으로 언더플로
  - log(0) = -inf, 손실 inf·기울기 NaN
  - 'log-softmax = (z - max) - log Σ exp(z - max): 로그 공간에서 계산'
  - logsumexp 항이 log 1 이상이라 안전
  - 프레임워크는 로짓을 받는 손실 함수(cross_entropy with logits)를 쓰는 이유
  modelAnswerKo: '정답 클래스 로짓이 최댓값보다 아주 작으면(float32 로 약 100 이상 차이) softmax 가 그 클래스 확률을 0 으로 언더플로시킵니다. 그다음 log 를 씌우면 -inf 가 되어 손실이 무한대가 되고, 역전파에서 NaN 이 퍼집니다. log-softmax 를 z - max - log Σ exp(z - max) 로 직접 계산하면 정답 클래스의 값은 그냥 (z_y − max) − log Σ exp(z − max) 라는 유한한 음수로 남습니다(= z_y − logsumexp(z)). logsumexp 안의 합은 최댓값 항 때문에 1 이상이라 log 도 안전합니다. 그래서 PyTorch 의 cross_entropy 처럼 확률이 아니라 로짓을 받는 손실 함수를 씁니다.'
  maxScore: 10
- id: io-mlc-c01-f2
  order: 2
  promptMd: 교차 엔트로피의 로짓에 대한 기울기가 softmax − one-hot 이 되는 것을 유도하고, 이 형태가 학습에 왜 좋은지 말하세요.
  hintKo: 손실을 -z_y + log Σ exp(z_j) 로 쓰고 z_k 로 미분해 보세요.
  rubricKeywords:
  - L = -z_y + log Σ_j exp(z_j)
  - ∂L/∂z_k = softmax_k - 1[k = y]
  - 오차 크기에 비례하는 기울기, 포화 없음
  - 배치 평균이면 N 으로 나눔
  - 수치 기울기(유한 차분)로 구현 검증
  modelAnswerKo: '로그 확률을 풀면 L = -z_y + log Σ_j exp(z_j) 입니다. z_k 로 미분하면 첫 항은 k = y 일 때만 -1, 둘째 항은 exp(z_k) / Σ exp(z_j) = softmax_k 이므로 기울기는 softmax_k − 1[k = y] 입니다. 예측 확률과 정답의 차이 그대로라서, 틀린 정도에 비례해 기울기가 커지고 맞을수록 0 에 가까워집니다. 시그모이드 출력에 제곱 오차를 쓸 때처럼 출력이 포화되어 크게 틀렸는데도 기울기가 사라지는 문제가 없습니다. 배치 평균 손실이면 N 으로 나누고, 구현은 유한 차분으로 만든 수치 기울기와 비교해 검증합니다.'
  maxScore: 10
- id: io-mlc-c01-f3
  order: 3
  promptMd: 클래스가 10만 개인 언어 모델 출력층에서 softmax 교차 엔트로피의 메모리와 계산이 문제가 됩니다. 어떻게 대처하나요?
  hintKo: 로짓 행렬의 크기(배치 × 시퀀스 × 어휘)를 계산해 보세요.
  rubricKeywords:
  - 로짓 텐서 B×T×V 가 활성 메모리를 지배
  - 손실을 청크 단위로 계산하거나 로짓을 만들지 않고 융합(fused) 커널로 계산
  - 계산·저장을 bf16 로 하되 logsumexp 는 float32 로
  - '학습 근사: 샘플드 softmax·NCE (word2vec 의 음성 샘플링은 NCE 를 단순화한 별개 기법)'
  - 추론은 마지막 위치 로짓만, 역전파 저장 없음(어휘 전체 로짓은 필요)
  modelAnswerKo: '배치 8, 길이 4096, 어휘 10만이면 로짓만 33억 개라 float32 로 13GB 가 넘고, 기울기까지 같은 크기가 필요합니다. 그래서 시퀀스를 청크로 나눠 청크마다 로짓을 만들고 손실·기울기를 구한 뒤 버리거나, 마지막 행렬곱과 교차 엔트로피를 합친 융합 커널로 전체 로짓 행렬을 메모리에 두지 않습니다. 혼합 정밀도에서도 logsumexp 누적은 float32 로 해 정밀도를 지킵니다. 옛 방식으로는 샘플링한 일부 클래스로만 정규화하는 샘플드 softmax 나 NCE 가 있지만, 기울기가 편향되거나 보정이 필요합니다. 추론에서는 매 스텝 마지막 위치 하나의 로짓만 구하고 역전파용 활성값·기울기를 저장하지 않으므로 부담이 학습보다 훨씬 작습니다. 다만 상위 몇 개를 고르려 해도 어휘 전체의 로짓은 계산해야 합니다.'
  maxScore: 10
---

## 문제

numpy 로 수치적으로 안정한 softmax 와 다중 클래스 교차 엔트로피 손실, 그리고 로짓에 대한 기울기를 구현하세요. 로짓이 `[1000, 1001, 1002]` 처럼 커도 깨지지 않아야 합니다.

## 해설

**핵심 성질**: 모든 로짓에 같은 상수를 빼도 softmax 는 변하지 않는다. $\mathrm{softmax}(z)_i = e^{z_i - c} / \sum_j e^{z_j - c}$. 최댓값 $c = \max_j z_j$ 를 빼면 지수의 최댓값이 $e^0 = 1$ 이 되어 오버플로가 없고, 분모가 1 이상이라 0 으로 나누지도 않는다.

손실은 확률이 아니라 **로그 확률**로 바로 계산한다.

$$\log \mathrm{softmax}(z)_i = (z_i - c) - \log \sum_j e^{z_j - c}$$

기울기는 $\partial L / \partial z = \mathrm{softmax}(z) - \text{one-hot}(y)$ 다.

```python
import numpy as np


def log_softmax(z, axis=-1):
    # 최댓값을 빼도 결과는 같다: softmax(z) = softmax(z - c). exp 가 넘치지 않는다.
    z = z - z.max(axis=axis, keepdims=True)
    return z - np.log(np.exp(z).sum(axis=axis, keepdims=True))


def softmax(z, axis=-1):
    return np.exp(log_softmax(z, axis))


def cross_entropy(logits, y):
    # logits: (N, C), y: (N,) 정답 클래스 번호. 평균 손실과 logits 에 대한 기울기를 돌려준다.
    n = logits.shape[0]
    logp = log_softmax(logits)
    loss = -logp[np.arange(n), y].mean()
    grad = np.exp(logp)
    grad[np.arange(n), y] -= 1  # softmax - one_hot
    return loss, grad / n


big = np.array([[1000.0, 1001.0, 1002.0]])
print(softmax(big).round(3))
print(round(cross_entropy(big, np.array([2]))[0], 4))
```

출력은 `[[0.09  0.245 0.665]]` 와 `0.4076` 이다. 최댓값을 빼지 않고 `np.exp(1000)` 을 계산하면 `inf` 가 되고 `inf / inf` 로 결과가 `nan` 이다.

면접에서 확인하는 것:

- **안정화 이유를 말하는가**: 상수 이동 불변성, 오버플로와 언더플로 둘 다.
- **확률을 거치지 않는가**: `np.log(softmax(z))` 는 아주 작은 확률이 0 으로 떨어져 `-inf` 가 된다.
- **기울기 검증**: 유한 차분 $\frac{L(z + \epsilon e_k) - L(z - \epsilon e_k)}{2\epsilon}$ 과 비교한다.
- **배치 축**: `keepdims=True` 로 브로드캐스트를 맞추고, 평균 손실이면 기울기도 $N$ 으로 나눈다.
