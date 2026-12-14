---
id: boost-ml-006
topicId: machine-learning
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- rs
- ds
reviewTarget:
  noteId: boost-ml-index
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
  - 'P1 followUps[0]·[2]: 비중심화 첫 축이 평균 방향이 되는 조건, randomized SVD 메모리 비교, Truncated SVD 와 중심화 PCA 구분. 반영: 소유자 수정(fix/mle-gemini-boost-2)'
  at: '2026-12-14'
followUps:
- id: boost-ml-006-f1
  order: 1
  promptMd: PCA에서 투영된 데이터의 분산을 최대화하는 것이 왜 $L_2$ 복원 오차를 최소화하는 데이터 압축 문제와 수학적으로 동치인지 보이고, 입력 데이터를 평균 중심화(mean centering)하지 않으면 주성분이 어떻게 왜곡되는지 설명하세요.
  hintKo: 직교 투영에 피타고라스 정리를 적용해 전체 제곱 노름을 투영 노름과 잔차 노름의 합으로 분해하세요.
  rubricKeywords:
  - 직교 투영으로 원 벡터 노름을 투영 노름과 복원 오차로 분해
  - 전체 분산은 상수이므로 복원 오차 최소화가 투영 분산 최대화와 동치
  - 잔여 복원 오차는 버린 고유값들의 합과 일치
  - 평균 중심화 미적용 시 공분산이 아닌 2차 적률 행렬 분해
  - 평균이 공분산 최대 고유값보다 크면 첫 축이 분산 방향 대신 평균 벡터 방향으로 왜곡
  modelAnswerKo: '평균 중심화된 데이터 $x_i \in \mathbb{R}^d$를 정규직교 기저 $U_k \in \mathbb{R}^{d \times k}$($U_k^\top U_k = I_k$)로 압축·복원한 벡터는 $\hat{x}_i = U_k U_k^\top x_i$입니다. 복원 잔차 $x_i - \hat{x}_i$와 투영 벡터 $\hat{x}_i$는 서로 직교하므로 피타고라스 정리에 의해 $\|x_i\|_2^2 = \|U_k^\top x_i\|_2^2 + \|x_i - \hat{x}_i\|_2^2$가 성립합니다. 이를 전체 표본에 평균 내면 평균 제곱 복원 오차는 $\operatorname{tr}(\Sigma) - \operatorname{tr}(U_k^\top \Sigma U_k)$가 되며, 총 분산 $\operatorname{tr}(\Sigma)$는 고정이므로 복원 오차 최소화는 투영 분산 $\operatorname{tr}(U_k^\top \Sigma U_k)$ 최대화와 정확히 동치입니다. 이때 최소 복원 오차는 버려진 하위 고유값의 합 $\sum_{j=k+1}^d \lambda_j$입니다.


    만약 입력 데이터에서 평균 $\mu$를 빼지 않으면 $\frac{1}{n}X^\top X = \Sigma + \mu\mu^\top$이 되어 공분산 행렬이 아닌 원점 기준 2차 적률 행렬을 분해하게 됩니다. 데이터가 원점에서 멀리 떨어져 있을수록 $\mu\mu^\top$ 항이 지배적이 되어 첫 번째 주성분이 데이터 내부의 최대 분산 축이 아니라 원점에서 데이터 중심을 향하는 평균 벡터 $\mu$ 방향으로 쏠리게 됩니다.'
  maxScore: 10
- id: boost-ml-006-f2
  order: 2
  promptMd: 원 해설은 분산이 작은 주성분을 버리면 노이즈가 제거된다고 설명합니다. 이 가정이 깨져 PCA가 오히려 성능을 해치는 대표적인 상황 세 가지(피처 스케일, 지도학습 분류 신호, 이상치)를 들고, 각각 어떻게 대응할지 설명하세요.
  hintKo: PCA가 비지도 방식이며 제곱 거리에 의존하고 스케일 불변이 아니라는 성질에서 출발하세요.
  rubricKeywords:
  - 스케일 불변이 아니므로 단위 큰 피처가 주성분 지배
  - 지도학습에서 클래스 분리 신호가 저분산 축에 존재할 수 있음
  - 제곱 노름 민감성 때문에 소수 이상치가 주성분 축 회전
  - 표준화로 스케일 보정 및 LDA 등 지도 차원 축소 고려
  - 이상치 제거 또는 Robust PCA 적용
  modelAnswerKo: '첫째, PCA는 스케일 불변이 아니므로 피처 단위가 다르면(예: 미터와 밀리미터) 단순히 수치 범위가 큰 피처가 분산의 대부분을 차지해 정보량이 적은 축이 첫 주성분으로 선택됩니다. 둘째, PCA는 타깃 레이블을 보지 않는 비지도 기법이므로, 두 클래스가 넓은 분산 축에 나란히 놓이고 좁은 수직 축으로만 분리되는 분포에서는 저분산 주성분을 버리는 순간 핵심 분류 신호까지 함께 사라집니다. 셋째, 제곱 $L_2$ 노름을 최적화하므로 소수의 극단적 이상치만 있어도 분산이 크게 부풀어 주성분 방향이 이상치 쪽으로 왜곡됩니다.


    피처 단위가 다를 때는 PCA 전에 훈련 세트 통계로 평균 0, 분산 1로 표준화해야 합니다. 지도학습 성능이 목적이라면 PCA에만 의존하지 말고 클래스 간 분산 대비 클래스 내 분산을 고려하는 LDA나 종단간 임베딩·정규화 모델을 비교하며, 교차 검증으로 차원 수 $k$를 타깃 지표 기준으로 선택해야 합니다. 이상치가 심한 데이터에는 사전 이상치 클리핑이나 데이터 행렬을 저랭크 성분과 희소 이상치 성분으로 분리하는 Robust PCA를 적용합니다.'
  maxScore: 10
- id: boost-ml-006-f3
  order: 3
  promptMd: 샘플 수 $n = 2{,}000$, 피처 수 $d = 50{,}000$인 밀집 행렬에서 상위 $k = 50$개 주성분만 구하려 합니다. $d \times d$ 공분산 행렬을 직접 만드는 방식과 $n \times n$ 그람 행렬 $XX^\top$ 또는 Randomized SVD를 쓰는 방식의 메모리(FP64 기준)와 계산량을 비교하고, $X$가 초고차원 희소 행렬일 때 평균 중심화가 일으키는 문제와 해결책을 설명하세요.
  hintKo: 두 정방행렬의 원소 수 차이와 희소 행렬에서 평균을 직접 뺄 때 0 원소들이 어떻게 변하는지 계산하세요.
  rubricKeywords:
  - d×d 공분산 행렬은 20GB 메모리와 O(d^3) 연산으로 비현실적
  - n×n 그람 행렬은 32MB로 625배 절감하고 X^T u로 주성분 복원
  - Randomized SVD는 O(ndk) 연산으로 상위 k개만 근사
  - 희소 행렬에 직접 평균 중심화 시 밀집화되어 메모리 폭발
  - Truncated SVD 또는 암묵적 중심화 행렬-벡터 곱으로 해결
  modelAnswerKo: '중심화된 행렬 $X \in \mathbb{R}^{2000 \times 50000}$에서 $d \times d$ 공분산 행렬을 직접 만들면 원소 수가 $2.5 \times 10^9$개로 FP64(8바이트) 기준 20 GB(약 18.6 GiB)가 필요하고 고유값 분해에 $O(d^3)$ 연산이 들어 비현실적입니다. 반면 $n \ll d$이므로 $n \times n$ 그람 행렬 $XX^\top$은 원소가 $4 \times 10^6$개, FP64 기준 32 MB(625배 절감)에 불과합니다. $XX^\top u_j = \sigma_j^2 u_j$를 $O(n^2 d + n^3)$에 구한 뒤 상위 $k$개 주성분을 $v_j = \frac{1}{\sigma_j} X^\top u_j$로 복원할 수 있습니다. 한발 더 나아가 Randomized SVD는 $X$와 $X^\top$의 소수 번 행렬 곱만으로 상위 $k$개 성분을 대략 $O(ndk)$ 연산에 구해 정방행렬을 아예 만들지 않습니다(공분산 방식은 $X^\top X$ 구성에 $O(nd^2)$, 고유값 분해에 $O(d^3)$ 가 듭니다). 추가 메모리도 $O((n+d)\ell)$개 원소(스케치 폭 $\ell$)라 $\ell = 50$ 이면 수십 MB 수준입니다.


    만약 $X$가 TF-IDF 같은 초고차원 희소 행렬이라면 모든 원소에서 열 평균 $\mu_j$를 직접 빼는 순간 대부분의 0이 $-\mu_j$로 바뀌어 행렬이 완전히 밀집(dense)되고 메모리가 폭발합니다. 차원 축소 자체가 목적이면 중심화를 생략하고 희소 행렬에 직접 저랭크 분해를 적용하는 Truncated SVD를 쓸 수 있지만 이는 중심화 PCA 와 다른 행렬을 분해하는 것이고, 중심화 PCA 의 주성분이 필요하면 반복·랜덤화 SVD 내부에서 명시적으로 행렬을 수정하지 않고 $(X - \mathbf{1}\mu^\top)v = Xv - \mathbf{1}(\mu^\top v)$ 형태의 암묵적(implicit) 행렬-벡터 연산을 수행합니다.'
  maxScore: 10
---

## 문제

PCA는 차원 축소 기법이면서, 데이터 압축 기법이기도 하고, 노이즈 제거기법이기도 합니다. 왜 그런지 설명해주실 수 있나요?

## 해설

PCA(Principle Component Analysis)는 **입력 데이터의 공분산 행렬을 기반으로 고유벡터를 생성하고 이렇게 구한 고유 벡터에 입력 데이터를 선형 변환하여 차원을 축소하는 방법**이다. 차원은 곧 입력 데이터의 피처를 뜻하므로 데이터 압축 기법으로 볼 수도 있다.

또한 PCA는 고유값이 가장 큰, 즉 데이터의 분산이 가장 큰 순으로 주성분 벡터를 추출하는데, 가장 나중에 뽑힌 벡터보다 가장 먼저 뽑힌 벡터가 데이터를 더 잘 설명할 수 있기 때문에 노이즈 제거 기법이라고도 불린다.

**References**
- [6. 차원 축소 - 파이썬 머신러닝 완벽 가이드](http://www.yes24.com/Product/Goods/87044746?OzSrank=1)
- [[기술면접] 차원축소, PCA, SVD, LSA, LDA, MF 간단정리 (day1 / 201009) - Hui_dea](https://huidea.tistory.com/126)
