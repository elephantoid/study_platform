---
id: io-mlc-c03
topicId: machine-learning
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- ds
reviewTarget:
  cardId: boost-ml-020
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
  - 'P1 해설 코드: np.allclose 수렴 판정이 좌표 크기에 의존하고 반복 상한 종료 때 labels·centers 시점이 어긋남. 할당 불변 판정으로 바꾸고 평행이동 테스트 추가. 반영: 소유자 수정(fix/mle-gemini-review-2)'
  - 'P2 followUps[2]: (N, k, D) 는 거리 행렬이 아니라 중간 텐서. 반영: 소유자 수정(fix/mle-gemini-review-2)'
  at: '2026-12-10'
followUps:
- id: io-mlc-c03-f1
  order: 1
  promptMd: k-means 는 반드시 수렴하나요? 수렴한 결과가 최선이라고 할 수 있나요?
  hintKo: 할당 단계와 갱신 단계가 각각 목적 함수를 어떻게 바꾸는지 보세요.
  rubricKeywords:
  - 할당·갱신 단계 모두 관성(거리 제곱 합)을 늘리지 않음
  - 가능한 할당 수가 유한해 유한 단계 안에 멈춤
  - 지역 최솟값일 뿐, 전역 최적은 NP-난해
  - 여러 초기화(n_init)로 돌려 관성이 가장 작은 것 선택
  - k-means++ 는 기댓값 O(log k) 근사 보장
  modelAnswerKo: '할당 단계는 각 점을 가장 가까운 중심에 붙이므로 관성(거리 제곱 합)을 늘리지 않고, 갱신 단계는 각 군집의 평균이 거리 제곱 합을 최소로 하는 점이므로 역시 늘리지 않습니다. 점을 k 개로 나누는 방법은 유한하고 관성이 줄기만 하므로 유한 단계 안에 멈춥니다. 하지만 멈춘 곳은 지역 최솟값일 뿐이고, 전역 최적을 찾는 문제는 NP-난해입니다. 그래서 초기화를 여러 번 바꿔 돌리고 관성이 가장 작은 결과를 고릅니다. k-means++ 초기화는 기댓값으로 최적의 O(log k) 배 이내를 보장해 무작위 초기화보다 결과가 안정적입니다.'
  maxScore: 10
- id: io-mlc-c03-f2
  order: 2
  promptMd: 군집 수 k 를 어떻게 정하겠습니까? 엘보 방법의 한계도 말하세요.
  hintKo: 관성은 k 가 늘면 항상 줄어든다는 점에서 시작하세요.
  rubricKeywords:
  - 관성은 k 에 대해 단조 감소라 최소화로 고를 수 없음
  - 엘보는 꺾이는 지점이 모호할 때가 많음
  - 실루엣 점수·갭 통계
  - 'GMM 이면 BIC 같은 정보 기준'
  - 결국 다운스트림 용도(세그먼트 해석·운영 가능성)로 결정
  modelAnswerKo: '관성은 k 를 늘리면 항상 줄고 k 가 점 개수면 0 이 되므로, 관성 최소화로는 k 를 고를 수 없습니다. 엘보 방법은 k 에 따른 관성 곡선이 꺾이는 지점을 고르는데, 실제 데이터에서는 곡선이 매끄러워 꺾이는 지점이 모호한 경우가 많습니다. 군집 안 거리와 가장 가까운 다른 군집까지의 거리를 비교하는 실루엣 점수나, 무작위 기준 데이터와 비교하는 갭 통계를 함께 봅니다. 확률 모델인 가우시안 혼합으로 바꾸면 BIC 로 고를 수 있습니다. 실무에서는 결국 마케팅 세그먼트처럼 군집을 쓰는 목적에서 해석 가능하고 운영 가능한 k 를 고르는 경우가 많습니다.'
  maxScore: 10
- id: io-mlc-c03-f3
  order: 3
  promptMd: 이 구현은 거리를 계산하면서 (N, k, D) 중간 텐서를 만듭니다. N 이 1억이면 무엇이 문제이고 어떻게 바꾸겠습니까?
  hintKo: 메모리, 한 반복의 계산량, 데이터를 다 보지 않아도 되는 방법을 생각해 보세요.
  rubricKeywords:
  - (N, k, D) 중간 텐서 메모리 폭발
  - '‖x‖² − 2x·c + ‖c‖² 로 바꿔 행렬곱 하나로 계산'
  - 청크 단위 처리
  - 미니배치 k-means
  - 'faiss 등 GPU 라이브러리, 분산 구현'
  modelAnswerKo: '브로드캐스트로 만든 (N, k, D) 중간 텐서는 N 이 1억, k 가 100, D 가 64 면 float32 로 2.5TB 라 불가능합니다. 먼저 거리 제곱을 ‖x‖² − 2x·c + ‖c‖² 로 풀어 행렬곱 하나로 (N, k) 만 만들고, 그것도 크면 점을 청크로 나눠 처리합니다. 한 반복마다 전체 데이터를 다 보는 것 자체가 비싸므로, 작은 무작위 미니배치로 중심을 조금씩 갱신하는 미니배치 k-means 를 쓰면 품질은 약간 떨어지지만 훨씬 빠릅니다. 대규모에서는 faiss 같은 GPU 라이브러리나 분산 구현을 쓰고, 초기화도 k-means++ 의 병렬 변형을 씁니다.'
  maxScore: 10
---

## 문제

numpy 로 k-means 를 구현하세요. 초기화는 k-means++ 로 하고, 빈 군집과 수렴 조건을 어떻게 처리했는지 설명하세요.

## 해설

k-means 는 관성(inertia) $\sum_i \lVert x_i - c_{a(i)} \rVert^2$ 를 두 단계를 번갈아 줄인다.

1. **할당**: 각 점을 가장 가까운 중심에 붙인다.
2. **갱신**: 각 중심을 그 군집 점들의 평균으로 옮긴다.

**k-means++ 초기화**: 첫 중심은 무작위로 고르고, 다음 중심은 "이미 고른 중심까지 거리 제곱" 에 비례하는 확률로 뽑는다. 서로 멀리 떨어진 중심에서 출발해 나쁜 지역 최솟값에 빠질 가능성을 줄인다.

```python
import numpy as np


def kmeans(X, k, iters=100, seed=0):
    rng = np.random.default_rng(seed)
    # k-means++ 초기화: 이미 고른 중심에서 먼 점일수록(거리 제곱에 비례) 다음 중심으로 뽑힐 확률이 크다.
    centers = [X[rng.integers(len(X))]]
    for _ in range(k - 1):
        d2 = ((X[:, None] - np.array(centers)[None]) ** 2).sum(-1).min(1)
        centers.append(X[rng.choice(len(X), p=d2 / d2.sum())])
    centers = np.array(centers)
    labels = None
    for _ in range(iters):
        d2 = ((X[:, None] - centers[None]) ** 2).sum(-1)   # (N, k) 거리 제곱
        new_labels = d2.argmin(1)
        if labels is not None and np.array_equal(new_labels, labels):
            break  # 할당이 그대로면 중심도 그대로다. 좌표 크기와 무관한 수렴 판정
        labels = new_labels
        centers = np.array([X[labels == j].mean(0) if (labels == j).any() else centers[j] for j in range(k)])
    inertia = ((X - centers[labels]) ** 2).sum()
    return centers, labels, inertia


rng = np.random.default_rng(1)
true = np.array([[0, 0], [5, 5], [0, 5]])
X = np.concatenate([c + rng.normal(scale=0.5, size=(100, 2)) for c in true])
centers, labels, inertia = kmeans(X, 3)
print((np.round(centers[np.lexsort(centers.T[::-1])], 1) + 0.0).tolist())
print(round(inertia, 1))
```

출력은 `[[0.0, 0.0], [0.0, 5.0], [4.9, 5.0]]` 과 `134.0` 이다. 중심은 만든 세 군집 $(0,0), (0,5), (5,5)$ 를 되찾았다. 관성은 점 300개 × 2차원 × 분산 0.25 의 기댓값 150 근처다. `+ 0.0` 은 `-0.0` 출력을 없애려는 것이다.

구현의 선택:

- **빈 군집**: 점이 하나도 안 붙은 중심은 이전 위치에 둔다. 가장 먼 점이나 가장 큰 군집에서 점을 떼어 다시 시작하는 방법도 있다.
- **수렴 조건**: 할당이 바뀌지 않으면 멈추고(그러면 중심도 그대로다), 최대 반복 수로 상한을 둔다. 중심 이동량으로 판정하려면 `np.allclose` 의 기본 허용 오차처럼 좌표의 절대 크기에 따라 달라지는 기준 대신, 데이터 분산에 비례하는 허용 오차를 쓴다.
- **가정**: 유클리드 거리라 피처 스케일에 민감하고, 군집이 비슷한 크기의 둥근 모양이라고 가정한다. 길쭉하거나 밀도가 다른 군집은 GMM 이나 DBSCAN 이 맞다.
