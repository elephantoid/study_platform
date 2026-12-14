---
id: boost-ml-023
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
  by: claude-code
  model: rule-based/extract_interview@1 + claude-sonnet-5-5
  at: '2026-12-10'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - '재검수: 이전 지적(P0 교차검증, P1 분기 이득) 해결 확인'
  - 'P1 followUps[0]: 사후 가지치기에서 이득이 음수인 상위 분기도 남을 수 있음. 반영: 소유자 수정(fix/mle-gemini-rest)'
  at: '2026-12-15'
followUps:
- id: boost-ml-023-f1
  order: 1
  promptMd: XGBoost의 2차 테일러 목적함수에서 리프 가중치와 분기 이득이 어떻게 나오는지 설명하세요. `min_child_weight`는 무엇을 제한합니까?
  hintKo: 리프별 1차·2차 미분 합을 각각 G, H로 두고 가중치에 대해 최소화하세요.
  rubricKeywords:
  - g_i·h_i로 2차 근사
  - 최적 리프 가중치 −G/(H+λ)
  - 좌·우 분리 전후 점수 차이에서 γ 차감
  - γ 뺀 이득이 양수 아닌 분기는 사전 차단하거나, max_depth 까지 키운 뒤 리프 쪽부터 가지치기
  - min_child_weight는 Hessian 합의 하한
  modelAnswerKo: '새 트리 $f$를 더할 때 손실을 $\sum_i[g_if(x_i)+\tfrac12h_if(x_i)^2]+\gamma T+\tfrac12\lambda\sum_jw_j^2$로 근사합니다. 리프의 합을 $G=\sum g_i$, $H=\sum h_i$라 하면 가중치에 대한 미분은 $G+(H+\lambda)w$이고, 이를 0으로 놓은 최적 가중치는 $w^*=-G/(H+\lambda)$입니다.


    분기 이득은 $\tfrac12[G_L^2/(H_L+\lambda)+G_R^2/(H_R+\lambda)-G^2/(H+\lambda)]-\gamma$이고, 구현에 따라 이 값이 양수가 아닌 분기를 평가할 때 바로 막기도 하고(사전 차단), 상위 분기의 이득이 음수여도 하위에서 큰 이득이 날 수 있으므로 `max_depth` 까지 키운 뒤 두 자식이 모두 리프인 분기부터 거슬러 올라가며 이득이 음수인 분기를 리프로 합치기도 합니다(사후 가지치기). 사후 가지치기에서는 아래 분기가 남으면 자기 이득이 음수인 상위 분기도 최종 트리에 남습니다. 로지스틱 손실에서는 $g=p-y$, $h=p(1-p)$입니다. `min_child_weight`는 단순 샘플 수가 아니라 자식 노드의 Hessian 합이 너무 작은 분기를 막아 신뢰하기 어려운 리프를 제한합니다.'
  maxScore: 10
- id: boost-ml-023-f2
  order: 2
  promptMd: XGBoost가 결측값의 기본 분기 방향을 학습하는 원리와, 학습·서빙의 결측 패턴이 달라질 때 생기는 문제를 설명하세요.
  hintKo: 결측 샘플을 왼쪽과 오른쪽에 각각 보냈을 때의 이득을 비교하세요.
  rubricKeywords:
  - 결측을 양쪽에 보내 이득이 큰 방향 선택
  - 결측 자체의 예측 정보 활용
  - 서빙 결측률 변화는 분포 이동
  - NaN과 0 표현 불일치
  - 특징별 결측률 모니터링과 동일 전처리
  modelAnswerKo: '각 분기 후보에서 결측 샘플을 모두 왼쪽에 보낸 경우와 오른쪽에 보낸 경우의 이득을 비교해 더 좋은 쪽을 기본 방향으로 저장합니다. 따라서 결측 여부가 라벨과 관련된 경우 그 정보도 활용할 수 있습니다.


    이 방향은 학습 데이터의 결측 원인과 비율에 맞춰진 것입니다. 서빙 파이프라인 장애로 결측률이 늘거나 학습에서는 NaN, 서빙에서는 0으로 표현하면 샘플이 다른 경로로 몰려 예측이 변합니다. 학습과 서빙이 같은 전처리 코드를 쓰게 하고 특징별 결측률과 예측 분포를 모니터링해야 합니다. 운영에서 예상되는 결측 패턴을 검증 세트에도 포함해 견고성을 확인합니다.'
  maxScore: 10
- id: boost-ml-023-f3
  order: 3
  promptMd: 데이터가 1억 행, 특징이 수천 개라 exact 분기 탐색이 느립니다. 히스토그램 방식은 무엇을 줄이고 어떤 정확도·메모리 트레이드오프가 있습니까?
  hintKo: 모든 고유값 대신 정해진 수의 bin 경계만 후보로 보는 방법을 설명하세요.
  rubricKeywords:
  - 연속 특징을 최대 max_bin개로 양자화
  - 후보 수와 메모리 접근 감소
  - 부모−한 자식으로 다른 자식 히스토그램 계산
  - bin이 적으면 분기 해상도 손실
  - 행·열 샘플링과 외부 메모리·분산 학습
  modelAnswerKo: 'exact 방식은 정렬된 모든 고유값을 분기 후보로 훑습니다. 히스토그램 방식은 각 특징을 최대 `max_bin`개의 구간으로 양자화하고 구간별 $G$, $H$만 모아 경계만 평가해 후보 수와 메모리 접근을 크게 줄입니다. 한 자식의 히스토그램을 계산하면 다른 자식은 부모 히스토그램에서 빼서 얻을 수도 있습니다.


    bin이 적으면 실제 최적 분기점이 구간 안에 묻혀 정확도가 낮아질 수 있고, bin을 늘리면 메모리와 시간이 다시 증가합니다. 행·열 서브샘플링, 외부 메모리, 분산 학습으로 더 확장할 수 있으며 최종 설정은 검증 성능뿐 아니라 학습 시간과 피크 메모리를 함께 비교합니다.'
  maxScore: 10
---

## 문제

XGBoost을 아시나요? 왜 이 모델이 캐글에서 유명할까요?

## 해설

**XGBoost(eXtreme Gradient Boosting)** 이란, 트리 기반의 앙상블 학습에서 가장 각광받고 있는 알고리즘 중 하나이다. Kaggle 경연대회에서 상위를 차지한 많은 과학자들이 XGBoost를 이용하면서 널리 알려졌다. GBM에 기반하고 있지만, GBM의 단점인 느린 수행시간 및 과적합 규제(Regularization) 부재 등의 문제를 해결해서 각광받고 있다.

XGBoost의 장점은 다음과 같다.

- 분류와 회귀영역에서 **뛰어난 예측 성능**을 발휘한다.
- XGBoost는 병렬처리를 사용하여, GBM 대비 **빠른 수행시간**을 보인다.
- **Regularization, Early Stopping** 기능을 통해 오버피팅을 방지할 수 있다.
- Tree Pruning(가지치기) 제공한다. 미리 정해둔 max_depth까지만 split하고 pruning을 하고, 거꾸로 올라가면서 positive gain이 없는 노드를 삭제한다.
- 자체적으로 결측치를 처리해준다.
- 매 iteration마다 교차검증을 수행한다.

**GBM(Gradient Boosting Algorithm)** 이란 회귀분석 또는 분류 분석을 수행할 수 있는 **예측모형**이며 예측모형의 **앙상블 방법론** 중 **부스팅** 계열에 속하는 알고리즘이다. LightGBM, CatBoost, XGBoost는 모두 GBM을 기반으로 만들어졌다. (자세한 내용은 [Gradient Boosting Algorithm의 직관적인 이해 - DeepPlay](https://3months.tistory.com/368) 참고)

> **💡 boosting 이라는 테크닉 자체가 sequential 한데 어떻게 병렬처리를 할까?**  
> 세가지 가능성이 제기된다. 나뉜 분기마다 각각 병렬처리하거나, 분기가 나뉘는 지점 계산을 병렬처리 하거나, 처음부터 feature별 정렬을 통해 병렬처리를 할 수 있다. (자세한 내용은 [XGBoost의 병렬처리가 어떻게 가능할까? - GoLab](http://machinelearningkorea.com/2019/07/25/xgboost-%EC%9D%98-%EB%B3%91%EB%A0%AC%EC%B2%98%EB%A6%AC%EA%B0%80-%EC%96%B4%EB%96%BB%EA%B2%8C-%EA%B0%80%EB%8A%A5%ED%95%A0%EA%B9%8C/) 참고)

**References**
- [머신러닝 알고리즘-XGBoost - RosyPark](https://rosypark.tistory.com/59)
- [Gradient Boosting Algorithm의 직관적인 이해 - DeepPlay](https://3months.tistory.com/368)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 바로잡기**: 원문은 XGBoost 가 "매 iteration 마다 교차검증을 수행한다" 고 하지만, 보통의 학습(`xgb.train`, `XGBClassifier.fit`)은 교차검증을 하지 않는다. 별도 함수 `xgboost.cv()` 를 부르면 K 개 폴드 모델을 한 라운드씩 함께 키우며 라운드마다 교차검증 지표를 내므로, 최적 부스팅 라운드를 고를 때 쓴다.
