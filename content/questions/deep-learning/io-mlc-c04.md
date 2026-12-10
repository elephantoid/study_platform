---
id: io-mlc-c04
topicId: deep-learning
sourceId: interview-original
type: concept
difficulty: advanced
roles:
- mle
- rs
reviewTarget:
  cardId: io-mlc-c01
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
  - '재검수: 이전 fail 사유(h=1 로 레이아웃 실수 검증, 복잡도 h·투영 항, kv 머리 수) 해결 확인'
  - 'P1 followUps[2].rubricKeywords[0]: 복잡도 키워드가 고친 모범답안과 달리 단일 머리 기준으로 남음. 반영: 소유자 수정(fix/mle-gemini-rereview)'
  at: '2026-12-10'
followUps:
- id: io-mlc-c04-f1
  order: 1
  promptMd: 어텐션 점수를 왜 √d 로 나누나요? 나누지 않으면 학습에 어떤 일이 생기나요?
  hintKo: q 와 k 의 각 성분이 평균 0, 분산 1 로 독립일 때 내적의 분산을 구해 보세요.
  rubricKeywords:
  - 성분이 독립·분산 1 이면 q·k 의 분산은 d
  - 'd 가 크면 점수 차이가 커져 softmax 가 원핫에 가깝게 포화'
  - 포화된 softmax 의 기울기는 0 에 가까워 학습이 느려짐
  - √d 로 나누면 분산이 1 로 유지
  - 초기화·정규화(QK-norm 등)와도 관련
  modelAnswerKo: 'q 와 k 의 각 성분이 평균 0, 분산 1 이고 서로 독립이면 내적 q·k 는 d 개 항의 합이라 분산이 d 입니다. 머리 차원이 128 이면 점수의 표준편차가 약 11 이라 softmax 가 가장 큰 점수 하나에 거의 모든 확률을 주는 원핫 모양으로 포화됩니다. 포화된 softmax 는 야코비안이 0 에 가까워 기울기가 거의 흐르지 않아 학습이 느리거나 불안정합니다. √d 로 나누면 점수 분산이 1 로 유지되어 학습 초기부터 적당히 퍼진 주의 분포를 얻습니다. 큰 모델에서는 학습 중 로짓이 커지는 문제를 막으려고 q 와 k 를 정규화하는 QK-norm 을 추가로 쓰기도 합니다.'
  maxScore: 10
- id: io-mlc-c04-f2
  order: 2
  promptMd: 패딩 마스크를 넣었더니 어떤 행이 전부 NaN 이 됩니다. 원인과 해결책을 말하세요.
  hintKo: 한 행의 모든 점수가 -inf 일 때 softmax 계산을 따라가 보세요.
  rubricKeywords:
  - 행 전체가 마스크되면 max 가 -inf, -inf − (-inf) = NaN
  - 'exp 합이 0 이라 0/0'
  - 패딩 쿼리 행처럼 볼 키가 하나도 없는 경우
  - '-inf 대신 큰 음수(dtype 최솟값) 사용'
  - 완전 마스크 행은 출력 0 으로 두고 손실에서 제외
  - fp16 에서는 -1e9 가 오버플로
  modelAnswerKo: '한 행의 모든 점수가 -inf 이면 최댓값도 -inf 이고, z − max 가 -inf − (-inf) 라 NaN 이 됩니다. 최댓값을 빼지 않더라도 exp 의 합이 0 이라 0/0 이 됩니다. 패딩 위치의 쿼리처럼 볼 수 있는 키가 하나도 없는 행에서 생깁니다. 해결은 -inf 대신 dtype 의 최솟값 같은 유한한 큰 음수를 쓰거나, 완전히 마스크된 행을 감지해 출력을 0 으로 두는 것입니다. 그 위치는 손실 계산에서도 빼야 합니다. fp16 에서 -1e9 같은 상수를 쓰면 표현 범위를 넘어 -inf 가 되므로 dtype 에 맞는 값을 써야 합니다.'
  maxScore: 10
- id: io-mlc-c04-f3
  order: 3
  promptMd: 시퀀스 길이 T 에 대해 이 구현의 시간·메모리 복잡도는 얼마이고, 긴 문맥에서는 무엇이 병목인가요? 생성 시에는 어떻게 다르게 계산하나요?
  hintKo: scores 행렬의 크기와, 토큰을 하나씩 생성할 때 이전 토큰의 k·v 를 다시 계산할 필요가 있는지 생각해 보세요.
  rubricKeywords:
  - 점수 행렬 머리마다 T×T, 어텐션 시간 O(h·T²·d) = O(T²D)·메모리 O(h·T²), 투영 O(T·D²)
  - '긴 문맥: T² 점수 행렬의 메모리·HBM 왕복이 병목'
  - FlashAttention 은 타일링·온라인 softmax 로 T² 행렬을 만들지 않음(정확한 계산)
  - '생성 시: 이전 토큰의 k·v 를 KV 캐시에 두고 새 쿼리 하나만 계산'
  - 'KV 캐시 메모리는 층 × 길이 × kv 머리 수 × 머리 차원에 비례, GQA 는 kv 머리 수를 줄임'
  modelAnswerKo: '점수 행렬이 머리마다 T×T 라 어텐션 부분은 머리 h 개를 합쳐 시간 O(h·T²·d) = O(T²D), 메모리 O(h·T²) 이고, 네 번의 선형 투영 O(T·D²) 이 더해집니다. 길이가 길면 T² 항이 지배합니다. 길이 32K 면 머리 하나의 점수 행렬만 10억 개 원소라, 이 행렬을 GPU 메모리에 만들고 읽고 쓰는 것이 병목입니다. FlashAttention 은 q, k, v 를 타일로 나눠 빠른 온칩 메모리에서 계산하고 softmax 를 온라인으로 누적해, T×T 행렬을 메모리에 만들지 않고도 같은 결과를 냅니다. 계산량은 그대로지만 메모리 이동이 크게 줄어듭니다. 생성할 때는 인과 마스크 덕분에 이전 토큰의 k 와 v 가 바뀌지 않으므로 KV 캐시에 저장해 두고, 새 토큰 하나의 쿼리로 캐시 전체에 어텐션합니다. 그 대신 캐시 메모리가 층 수 × 길이 × kv 머리 수 × 머리 차원에 비례해 커지므로 GQA 같은 기법으로 kv 머리 수를 줄입니다.'
  maxScore: 10
---

## 문제

numpy 로 인과(causal) 마스크가 있는 멀티헤드 셀프 어텐션의 순전파를 구현하세요. 입력은 `(T, D)` 행렬 하나이고, 머리 수 `h` 와 투영 행렬 `Wq, Wk, Wv, Wo` 가 주어집니다. 구현이 맞는지 어떻게 확인하겠습니까?

## 해설

스케일드 닷 프로덕트 어텐션은

$$\mathrm{Attention}(Q, K, V) = \mathrm{softmax}\!\left(\frac{QK^\top}{\sqrt{d}} + M\right) V$$

이고 $M$ 은 보면 안 되는 자리에 $-\infty$ 를 둔 마스크다. 인과 마스크는 위치 $t$ 가 $t$ 이하만 보게 하는 하삼각 행렬이다. 멀티헤드는 $D$ 를 $h$ 개로 나눠 각 머리가 $d = D / h$ 차원에서 따로 어텐션하고 이어 붙인 뒤 $W_o$ 로 섞는다.

```python
import numpy as np


def softmax(z):
    z = z - z.max(-1, keepdims=True)
    e = np.exp(z)
    return e / e.sum(-1, keepdims=True)


def attention(q, k, v, mask=None):
    # q: (..., Tq, d), k·v: (..., Tk, d). mask 가 False 인 자리는 보지 못한다.
    scores = q @ np.swapaxes(k, -1, -2) / np.sqrt(q.shape[-1])
    if mask is not None:
        scores = np.where(mask, scores, -np.inf)
    return softmax(scores) @ v


def multi_head_attention(x, Wq, Wk, Wv, Wo, h, causal=True):
    # x: (T, D). 각 W 는 (D, D). D 를 h 개 머리로 나눠 따로 어텐션한 뒤 이어 붙인다.
    T, D = x.shape
    split = lambda m: m.reshape(T, h, D // h).transpose(1, 0, 2)   # (h, T, d)
    q, k, v = split(x @ Wq), split(x @ Wk), split(x @ Wv)
    mask = np.tril(np.ones((T, T), dtype=bool)) if causal else None
    out = attention(q, k, v, mask)                                 # (h, T, d)
    return out.transpose(1, 0, 2).reshape(T, D) @ Wo


rng = np.random.default_rng(0)
T, D, h = 5, 8, 2
x = rng.normal(size=(T, D))
Wq, Wk, Wv, Wo = (rng.normal(size=(D, D)) / np.sqrt(D) for _ in range(4))
y = multi_head_attention(x, Wq, Wk, Wv, Wo, h)
y_prefix = multi_head_attention(x[:3], Wq, Wk, Wv, Wo, h)
print(y.shape, np.allclose(y[:3], y_prefix))
```

출력은 `(5, 8) True` 다. 두 번째 값이 인과성 검사다. 앞 3개 토큰의 출력이 뒤 토큰이 있든 없든 같아야 한다.

**구현 확인 방법**

- **인과성**: 위처럼 접두부만 넣은 결과와 비교한다. 뒤 토큰을 바꿔도 앞 출력이 그대로인지 봐도 된다.
- **기준 구현과 비교**: 같은 가중치로 `torch.nn.functional.scaled_dot_product_attention` 결과와 비교한다.
- **모양 실수**: `reshape(T, h, d)` 다음 `transpose` 를 빼고 `reshape(h, T, d)` 로 바로 모양만 맞추면(병합 때도 마찬가지) 에러 없이 토큰과 머리의 값이 섞인다. 머리가 1개면 머리 축 크기가 1 이라 이 실수가 드러나지 않으므로, $h \ge 2$ 에서 머리마다 가중치 조각(`Wq[:, i*d:(i+1)*d]` 등)으로 따로 계산한 단일 어텐션을 이어 붙인 결과와 비교한다.
- **확률 합**: 어텐션 가중치 행이 모두 1 로 합해지는지 본다.
