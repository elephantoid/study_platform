---
id: io-mlc-c02
topicId: machine-learning
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- ds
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
  - 'P1 followUps[2]: 루브릭의 평가 데이터 분리가 모범답안에 없음. 반영: 소유자 수정(fix/mle-gemini-review-2)'
  - 'P2 해설: log σ(z) 를 np.logaddexp(0, -z) 로 적어 부호가 반대. 반영: 소유자 수정(fix/mle-gemini-review-2)'
  at: '2026-12-10'
followUps:
- id: io-mlc-c02-f1
  order: 1
  promptMd: 학습 데이터가 완벽하게 선형 분리되면 정규화 없는 로지스틱 회귀는 어떻게 되나요? 실무에서는 어떻게 다루나요?
  hintKo: 모든 점을 맞힌 상태에서 가중치 크기를 두 배로 하면 손실이 어떻게 바뀌는지 보세요.
  rubricKeywords:
  - 가중치 크기를 키울수록 손실이 계속 줄어 최솟값이 없음
  - 가중치가 발산, 확률이 0/1 로 과신
  - 경사하강은 방향은 최대 마진 쪽으로 수렴하지만 크기는 끝없이 커짐
  - L2 정규화·조기 종료로 해가 유한해짐
  - 'statsmodels 등: 완전 분리 경고, 표준오차 폭발'
  modelAnswerKo: '모든 점을 맞히는 직선이 있으면, 그 방향으로 가중치 크기를 키울수록 모든 점의 예측 확률이 정답 쪽 0 또는 1 로 다가가 손실이 계속 줄어듭니다. 최솟값이 유한한 곳에 없으므로 경사하강을 오래 돌리면 가중치가 끝없이 커집니다. 방향은 최대 마진 분류기 쪽으로 천천히 수렴하지만 확률은 극단적으로 과신하게 됩니다. L2 정규화를 넣으면 크기에 벌점이 생겨 유한한 해가 생기고, 조기 종료도 비슷한 효과를 냅니다. 통계 패키지는 이 경우 완전 분리 경고를 내고 계수의 표준오차가 매우 커지므로 계수를 해석하면 안 됩니다.'
  maxScore: 10
- id: io-mlc-c02-f2
  order: 2
  promptMd: 피처 하나는 0~1 범위, 다른 하나는 0~100,000 범위입니다. 같은 학습률의 경사하강에서 무슨 일이 생기고 어떻게 고치나요?
  hintKo: 손실 곡면의 등고선 모양과 각 가중치의 기울기 크기를 생각해 보세요.
  rubricKeywords:
  - 큰 범위 피처의 기울기가 커서 학습률을 그에 맞춰 작게 잡아야 함
  - 작은 범위 피처는 거의 안 움직여 수렴이 매우 느림
  - 등고선이 길쭉한 타원, 조건수 증가로 지그재그
  - 표준화(평균 0, 분산 1)
  - 학습 데이터 통계로 맞추고 서빙에도 같은 변환
  - L2 벌점이 피처 단위에 따라 다르게 작용
  modelAnswerKo: '기울기는 피처 값에 비례하므로 큰 범위 피처의 가중치 기울기가 압도적으로 큽니다. 발산을 막으려면 학습률을 그 피처에 맞춰 아주 작게 잡아야 하고, 그러면 작은 범위 피처의 가중치는 거의 움직이지 않습니다. 손실 곡면이 한쪽으로 길쭉한 타원이라(조건수가 크다) 경사하강이 지그재그로 느리게 수렴합니다. 해결은 피처를 평균 0, 분산 1 로 표준화하는 것이고, 평균과 분산은 학습 데이터에서만 구해 서빙에도 똑같이 적용합니다. 표준화하지 않으면 L2 벌점도 피처 단위에 따라 다르게 걸려, 단위만 바꿔도 모델이 달라집니다.'
  maxScore: 10
- id: io-mlc-c02-f3
  order: 3
  promptMd: 행이 10억 개라 전체 배치 경사하강을 쓸 수 없습니다. 이 구현을 어떻게 바꾸겠습니까?
  hintKo: 한 번의 갱신에 쓰는 데이터 양과, 희소한 고차원 피처를 생각해 보세요.
  rubricKeywords:
  - 미니배치 SGD·데이터 스트리밍
  - 학습률 스케줄·Adam/Adagrad 류
  - 희소 피처(원핫·해싱)는 희소 행렬 연산
  - 'FTRL 같은 온라인 학습: 광고 CTR 에서 L1 희소성'
  - 분산 학습(데이터 병렬)과 평가 데이터 분리
  modelAnswerKo: '한 번 갱신에 전체 데이터를 보지 않고 섞은 데이터를 미니배치로 흘려보내는 SGD 로 바꿉니다. 데이터를 메모리에 다 올리지 않고 파일에서 스트리밍하며, 학습률은 감쇠 스케줄이나 피처별로 학습률을 조절하는 Adagrad 류를 씁니다. 대규모 로지스틱 회귀는 보통 범주형 피처를 해싱한 희소 고차원 입력이라, 0 이 아닌 피처만 갱신하는 희소 연산이 필수입니다. 광고 CTR 처럼 계속 데이터가 들어오면 FTRL 같은 온라인 학습으로 L1 희소성을 얻으며 갱신합니다. 더 크면 여러 작업자가 데이터를 나눠 기울기를 모으는 데이터 병렬로 학습합니다. 데이터를 한 번만 흘려보내므로 평가 데이터는 학습 스트림에서 미리 떼어 두고, 시간이 흐르는 데이터라면 학습 기간 뒤의 구간으로 평가합니다.'
  maxScore: 10
---

## 문제

numpy 로 L2 정규화를 넣은 이진 로지스틱 회귀를 경사하강으로 구현하세요. 손실과 기울기를 수식으로 말하고, 수치 안정성을 어떻게 챙겼는지 설명하세요.

## 해설

예측은 $p = \sigma(z)$, $z = Xw + b$ 이고 평균 이진 교차 엔트로피에 L2 벌점을 더한다.

$$L = -\frac{1}{N} \sum_i \big[y_i \log \sigma(z_i) + (1 - y_i) \log \sigma(-z_i)\big] + \frac{\lambda}{2} \lVert w \rVert^2$$

$1 - \sigma(z) = \sigma(-z)$ 를 쓴 형태다. $z$ 에 대한 기울기는 $p - y$ 로 단순하다. 그래서

$$\nabla_w L = \frac{1}{N} X^\top (p - y) + \lambda w, \qquad \nabla_b L = \frac{1}{N} \sum_i (p_i - y_i)$$

**수치 안정성**: `np.log(1 / (1 + np.exp(-z)))` 를 그대로 쓰면 $z$ 가 큰 음수일 때 `exp` 가 넘치고, $\sigma(z)$ 가 1 로 반올림되면 `log(1 - p)` 가 `-inf` 다. $\log \sigma(z) = -\log(1 + e^{-z})$ 를 `-np.logaddexp(0, -z)` 로 계산하면 두 문제가 없다.

```python
import numpy as np


def log_sigmoid(z):
    # log σ(z) = -log(1 + e^{-z}). logaddexp 로 z 가 크든 작든 넘치지 않게 계산한다.
    return -np.logaddexp(0.0, -z)


def fit_logreg(X, y, lr=0.1, l2=1e-2, steps=2000):
    # X: (N, D), y: (N,) 0/1. 평균 이진 교차 엔트로피 + L2 를 전체 배치 경사하강으로 줄인다.
    n, d = X.shape
    w, b = np.zeros(d), 0.0
    for _ in range(steps):
        z = X @ w + b
        p = np.exp(log_sigmoid(z))
        err = p - y                      # dL/dz
        w -= lr * (X.T @ err / n + l2 * w)
        b -= lr * err.mean()             # 절편은 정규화하지 않는다
    return w, b


def bce(X, y, w, b):
    z = X @ w + b
    return -(y * log_sigmoid(z) + (1 - y) * log_sigmoid(-z)).mean()


rng = np.random.default_rng(0)
X = rng.normal(size=(500, 2))
y = (X @ np.array([2.0, -1.0]) + 0.5 + rng.normal(scale=0.5, size=500) > 0).astype(float)
w, b = fit_logreg(X, y)
print(w.round(2), round(b, 2))
print(round(bce(X, y, w, b), 3), ((X @ w + b > 0) == y).mean())
```

출력은 `[ 3.13 -1.55] 0.68` 과 `0.206 0.936` 이다. 데이터를 만든 방향 $(2, -1)$ 과 절편 $0.5$ 를 그대로 되찾지는 않는다. 잡음의 크기가 로짓의 스케일을 정하기 때문이다. 대신 비율은 $w_1 / w_2 \approx -2.0$, $b / w_1 \approx 0.22$ 로 경계의 위치가 거의 같다.

면접에서 확인하는 것:

- **기울기가 $p - y$ 인 이유**: 시그모이드의 미분 $\sigma(1 - \sigma)$ 가 로그 손실의 분모와 상쇄된다.
- **절편은 정규화하지 않는다**: 데이터 평균 이동에 따라 결과가 바뀌면 안 된다.
- **수렴 확인**: 손실이 단조 감소하는지 보고, 볼록 문제라 학습률만 맞으면 전역 최솟값으로 간다.
