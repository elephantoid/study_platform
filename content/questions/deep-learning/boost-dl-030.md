---
id: boost-dl-030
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
  - '재검수: 이전 지적(P0 배치 크기 1 BN 동작) 해결 확인'
  at: '2026-12-15'
---

## 문제

BN 적용해서 학습 이후 실제 사용시에 주의할 점은? 코드로는?

## 해설

학습 과정에서는 미니 배치의 평균과 분산을 계산하여 배치 정규화를 적용하지만, 추론 시에는 학습 중에 이동 평균(running mean·running variance)으로 쌓아 둔 평균과 분산을 고정해 적용해야 한다(원 논문은 학습 데이터 전체의 통계를 쓰는 방식으로 설명하지만, 구현은 이동 평균으로 근사한다). 왜냐하면 사용자가 설정한 배치의 크기에 따라 추론 결과가 변할 수도 있기 때문이다.

**References**
- [Batch Normalization (ICML 2015) - SanghyukChun's Blog](http://sanghyukchun.github.io/88/)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

**코드(PyTorch)**: 추론 전에 반드시 `model.eval()` 을 호출한다. 이것이 `BatchNorm` 층이 배치 통계 대신 `running_mean`·`running_var` 를 쓰게 하고, 드롭아웃도 끈다. 학습을 재개할 때는 `model.train()` 으로 되돌린다.

```python
model.eval()
with torch.no_grad():          # 기울기 계산을 끈다(메모리 절약). eval() 과는 별개다
    pred = model(x)
```

**주의할 점**

- `torch.no_grad()` 만 쓰고 `eval()` 을 빼면 BN 이 여전히 배치 통계를 써서, 같은 입력도 함께 들어온 배치에 따라 출력이 달라진다. 배치 크기 1 이면 채널당 값이 하나뿐인 입력(예: `BatchNorm1d` 에 `(1, C)`)은 학습 모드에서 예외가 나고, 공간 차원이 있는 입력은 그 한 장의 공간 평균·분산으로 정규화돼 출력이 왜곡된다. `no_grad()` 안에서도 학습 모드면 이동 평균이 갱신된다.
- 이동 평균은 학습 데이터 분포의 통계다. 운영 입력 분포가 다르면 성능이 떨어지며, 이때 대상 도메인 데이터로 통계만 다시 추정하기도 한다.
- 미세조정 때 BN 통계를 동결할지는 boost-dl-028 의 꼬리질문에서 다룬다.
