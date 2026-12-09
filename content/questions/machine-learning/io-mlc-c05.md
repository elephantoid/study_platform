---
id: io-mlc-c05
topicId: machine-learning
sourceId: interview-original
type: concept
difficulty: intermediate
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
  - 'P2 해설 코드 주석: ''균등 난수가 처음 넘는 칸''이 F_i > u 와 반대로 읽힘. 반영: 소유자 수정(fix/mle-gemini-review-2)'
  at: '2026-12-10'
followUps:
- id: io-mlc-c05-f1
  order: 1
  promptMd: 같은 분포(클래스 100만 개)에서 1억 번 샘플링해야 합니다. 역CDF 이분 탐색보다 빠른 방법이 있나요?
  hintKo: 전처리에 시간을 써서 샘플 한 번의 비용을 상수로 만들 수 있는지 생각해 보세요.
  rubricKeywords:
  - '역CDF: 전처리 O(n), 샘플당 O(log n)'
  - '별칭(alias) 방법: 전처리 O(n), 샘플당 O(1)'
  - 칸마다 최대 두 결과와 임계값, 균등 난수 두 개(또는 하나)
  - 'numpy: 벡터화한 searchsorted 로 한 번에'
  - 분포가 자주 바뀌면 전처리 비용 때문에 이점 감소
  modelAnswerKo: '역CDF 방식은 누적합을 한 번 만들면 샘플마다 이분 탐색이라 O(log n) 입니다. 같은 분포에서 아주 많이 뽑으면 Walker 의 별칭(alias) 방법이 낫습니다. O(n) 전처리로 n 개 칸을 만드는데, 각 칸은 확률 1/n 을 최대 두 결과로 나눠 담고 임계값을 가집니다. 샘플링은 칸 하나를 균등하게 고르고 균등 난수 하나로 두 결과 중 하나를 정하므로 O(1) 입니다. numpy 라면 루프 대신 난수 1억 개를 한 번에 만들어 searchsorted 로 벡터화하는 것만으로도 크게 빨라집니다. 분포가 매번 바뀌는 경우(언어 모델의 다음 토큰)에는 전처리를 매번 해야 하므로 별칭 방법의 이점이 사라집니다.'
  maxScore: 10
- id: io-mlc-c05-f2
  order: 2
  promptMd: 온도, top-k, top-p 는 각각 분포를 어떻게 바꾸나요? 온도를 0 에 가깝게 하면 어떻게 되나요?
  hintKo: 로짓을 T 로 나누는 것과, 꼬리를 잘라내는 것의 차이를 생각해 보세요.
  rubricKeywords:
  - '온도: 로짓을 T 로 나눔, T < 1 이면 뾰족, T > 1 이면 평평'
  - 'T → 0: argmax(탐욕적 디코딩), T = 1: 원래 분포'
  - 'top-k: 상위 k 개만 남겨 재정규화, 분포 모양과 무관하게 k 고정'
  - 'top-p: 누적 확률 p 까지 남김, 확신이 높으면 후보가 적고 낮으면 많음'
  - 자르기는 긴 꼬리의 엉뚱한 토큰 방지, 다양성과 일관성의 트레이드오프
  modelAnswerKo: '온도는 로짓을 T 로 나눈 뒤 softmax 를 합니다. T 가 1 보다 작으면 큰 로짓이 더 강조되어 분포가 뾰족해지고, 1 보다 크면 평평해져 다양성이 늘어납니다. T 를 0 에 가깝게 하면 가장 큰 로짓의 토큰만 확률 1 을 가져 탐욕적 디코딩과 같아집니다. top-k 는 확률이 큰 k 개만 남기고 다시 정규화하는데, 모델이 확신할 때나 불확실할 때나 후보 수가 k 로 고정되는 것이 약점입니다. top-p 는 확률이 큰 순으로 누적이 p 에 처음 닿는 토큰까지 남겨, 확신이 높으면 후보가 적고 낮으면 많아집니다. 둘 다 긴 꼬리의 엉뚱한 토큰을 막는 대신 다양성을 줄이는 트레이드오프입니다.'
  maxScore: 10
- id: io-mlc-c05-f3
  order: 3
  promptMd: 누적합 없이 로짓만으로 범주 분포에서 정확히 샘플링하는 방법이 있나요? 어디에 쓰이나요?
  hintKo: 각 로짓에 독립적인 잡음을 더하고 argmax 를 취하는 방법을 생각해 보세요.
  rubricKeywords:
  - 'Gumbel-max: argmax(z_i + g_i), g_i ~ Gumbel(0, 1)'
  - g = -log(-log u), u 는 균등 난수
  - 결과 분포가 정확히 softmax(z)
  - 정규화 상수·누적합 불필요, 병렬화 쉬움
  - 'Gumbel-top-k 로 비복원 샘플링, Gumbel-softmax 로 미분 가능한 완화'
  modelAnswerKo: 'Gumbel-max 트릭이 있습니다. 각 로짓 z_i 에 독립적인 Gumbel 잡음 g_i = -log(-log u_i) 를 더하고 argmax 를 취하면, 그 결과가 정확히 softmax(z) 분포를 따릅니다. 정규화 상수나 누적합을 계산하지 않아도 되고 각 성분이 독립이라 GPU 에서 병렬화하기 쉽습니다. 상위 k 개를 취하면 비복원으로 k 개를 뽑는 Gumbel-top-k 가 되어 샘플링 기반 빔 탐색 등에 쓰입니다. argmax 를 온도가 있는 softmax 로 바꾼 Gumbel-softmax 는 이산 선택을 미분 가능하게 근사해 VAE 의 이산 잠재 변수 학습 같은 곳에 쓰입니다.'
  maxScore: 10
---

## 문제

확률 벡터가 주어졌을 때 범주(다항) 분포에서 샘플을 하나 뽑는 함수를 `random.random()` 만 써서 구현하세요. 이어서 언어 모델 디코딩에 쓰는 온도와 top-p(nucleus) 필터를 numpy 로 구현하세요.

## 해설

**역CDF 샘플링**: 누적합 $F_i = \sum_{j \le i} p_j$ 를 만들고 $u \sim U[0, 1)$ 를 뽑아 $u < F_i$ 인 첫 $i$ 를 고른다. 칸 $i$ 에 해당하는 구간 길이가 정확히 $p_i$ 라 $P(\text{결과} = i) = p_i$ 다. 누적합은 정렬되어 있으므로 이분 탐색으로 $O(\log n)$ 이다.

**top-p**: 온도로 나눈 로짓의 softmax 를 확률 순으로 정렬하고, 누적 확률이 $p$ 에 처음 닿는 토큰까지만 남긴 뒤 다시 정규화한다. 가장 확률이 큰 토큰은 늘 남는다.

```python
import bisect
import itertools
import random

import numpy as np


def sample_categorical(probs, rng):
    # 역CDF: 누적합을 만들고, 누적합이 [0, 1) 균등 난수 u 를 처음 넘는 칸(F_i > u 인 첫 i)을 이분 탐색으로 찾는다.
    cdf = list(itertools.accumulate(probs))
    u = rng.random() * cdf[-1]              # 합이 정확히 1 이 아니어도 안전하다
    return bisect.bisect_right(cdf, u)


def top_p_filter(logits, p=0.9, temperature=1.0):
    # 온도로 나눈 뒤, 확률이 큰 순으로 누적 p 를 처음 넘기는 토큰까지만 남기고 다시 정규화한다.
    z = logits / temperature
    probs = np.exp(z - z.max())
    probs /= probs.sum()
    order = np.argsort(-probs)
    keep = np.cumsum(probs[order]) - probs[order] < p   # 앞선 토큰들의 누적이 p 미만이면 남긴다
    out = np.zeros_like(probs)
    out[order[keep]] = probs[order[keep]]
    return out / out.sum()


rng = random.Random(0)
counts = [0, 0, 0]
for _ in range(100_000):
    counts[sample_categorical([0.2, 0.5, 0.3], rng)] += 1
print([round(c / 100_000, 2) for c in counts])
print(top_p_filter(np.log(np.array([0.5, 0.3, 0.15, 0.05])), p=0.9).round(3))
```

출력은 `[0.2, 0.5, 0.3]` 과 `[0.526 0.316 0.158 0.   ]` 이다. 두 번째 예에서 앞선 누적은 0, 0.5, 0.8, 0.95 라 0.9 미만인 앞 세 토큰이 남고, 그 합 0.95 로 다시 나눴다.

구현의 함정:

- **`bisect_right` 와 경계**: $u$ 가 누적합 값과 정확히 같을 때 다음 칸으로 넘어가야 구간이 $[F_{i-1}, F_i)$ 가 된다. 확률이 0 인 칸이 뽑히지 않는 것도 이 덕분이다.
- **합이 1 이 아닌 입력**: 부동소수점 누적 오차로 마지막 누적값이 0.9999… 이면 $u$ 가 그보다 커서 범위를 벗어날 수 있다. 마지막 누적값을 곱해 막았다.
- **top-p 경계 비교**: 위 예에서 $p = 0.8$ 로 두면, softmax 를 거친 확률이 정확히 0.5, 0.3 이 아니라서 앞선 누적이 0.8 보다 아주 조금 작게 나와 셋째 토큰까지 남는다. 누적이 $p$ 와 거의 같은 경계에서는 부동소수점 오차가 결과를 정하므로, 테스트는 경계에서 떨어진 값으로 하고 구현은 경계 처리 규칙(미만인가 이하인가)을 문서로 정해 둔다.
