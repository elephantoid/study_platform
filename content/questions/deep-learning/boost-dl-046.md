---
id: boost-dl-046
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
  at: '2026-12-07'
---

## 문제

학습시 필요한 GPU 메모리는 어떻게 계산하는가?

## 해설

Pytorch를 기준으로 볼 때 `something.to('cuda')`로 변환하는 모든 것들을 생각해보면 된다. 하지만 모델 가중치와 입력 배치만 세면 크게 모자란다. 학습에는 **가중치 + 기울기 + 옵티마이저 상태 + 활성값(역전파용으로 저장하는 중간 결과)** 이 모두 GPU 에 올라가고, 큰 모델에서는 뒤의 셋이 가중치보다 훨씬 크다. 아래 보강에서 항목별로 계산한다.

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

**파라미터 수 $P$ 에 비례하는 부분** (파라미터당 바이트)

| 설정 | 가중치 | 기울기 | 옵티마이저 상태 | 합 |
|---|---|---|---|---|
| fp32 + SGD(모멘텀) | 4 | 4 | 4 | 16 |
| fp32 + Adam | 4 | 4 | 8 ($m$, $v$) | 16 |
| 혼합 정밀도(bf16) + Adam | 2 | 2 | 12 (fp32 마스터 가중치·$m$·$v$) | 16 |

예: 70억 파라미터를 혼합 정밀도 Adam 으로 학습하면 이 부분만 약 $7 \times 10^9 \times 16$ B $\approx 112$ GB 다.

**활성값**: 순전파 중간 결과를 역전파를 위해 저장한다. 배치 크기 × 시퀀스 길이(또는 이미지 크기) × 은닉 크기 × 층 수에 비례하고, 어텐션 점수 행렬을 저장하면 길이의 제곱에도 비례한다. 배치나 길이를 키울 때 늘어나는 것은 이 부분이다.

**기타**: CUDA 컨텍스트와 라이브러리 작업 공간(수백 MB~수 GB), 할당기의 단편화.

**줄이는 방법**: 혼합 정밀도, 활성 체크포인팅(활성값 일부만 저장하고 역전파 때 다시 계산), 그래디언트 누적(작은 배치로 큰 배치 효과), ZeRO·FSDP 로 가중치·기울기·옵티마이저 상태를 여러 GPU 에 나눠 저장, 8비트 옵티마이저, LoRA 처럼 학습하는 파라미터 수 줄이기. 실제 값은 `torch.cuda.max_memory_allocated()` 로 한 단계를 돌려 재는 것이 가장 정확하다.
