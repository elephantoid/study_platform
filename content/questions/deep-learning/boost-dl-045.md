---
id: boost-dl-045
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
  model: rule-based/extract_interview@1 + claude-opus-5-5 + gemini-4-neon
  at: '2026-12-10'
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  reasons:
  - 1차 codex 검수 fail(지적 반영, fix/mle-gemini-boost-2) 뒤 재검수 pass
  - 재검수에서 남은 지적 P1·P2 3건(그중 반복 1건)은 코디네이터 지시로 이 PR 에서 반영하지 않음
  at: '2026-12-14'
followUps:
- id: boost-dl-045-f1
  order: 1
  promptMd: DDP 의 기울기 동기화에 쓰이는 Ring All-Reduce 에서 전송하는 기울기 총 크기가 $M$ 바이트이고(파라미터와 같은 dtype 이라고 가정) GPU 가 $N$ 장일 때, GPU 당 통신량을 유도하고 중앙 GPU 1장이 모든 기울기를 모아 재배포하는 방식과 비교하세요. $M=1\text{ GB}$, $N=8$ 일 때 두 방식의 병목 GPU 기준 송·수신량도 계산하세요.
  hintKo: Ring All-Reduce 를 Reduce-Scatter 와 All-Gather 두 단계로 나누어 각 단계의 링 홉 수와 청크 크기를 곱해 보세요.
  rubricKeywords:
  - Reduce-Scatter와 All-Gather 두 단계로 구성
  - GPU당 송신량 2(N-1)/N 곱하기 M으로 대역폭 최적
  - GPU 수 증가해도 GPU당 통신량이 2M으로 수렴
  - 중앙 집중 방식은 GPU 0 부하가 N에 비례해 병목
  - 1GB 8GPU 기준 링 1.75GB 대 중앙 7GB 계산
  modelAnswerKo: 'Ring All-Reduce 는 크기 $M$인 기울기를 $N$개 청크($M/N$)로 나눈 뒤 Reduce-Scatter 와 All-Gather 두 단계를 수행합니다. 각 단계는 $N-1$번의 링 전달로 이루어지며 매 스텝 GPU 마다 크기 $M/N$ 청크를 이웃으로 송신하고 반대편에서 수신합니다. 따라서 두 단계를 합친 GPU 당 송신량(수신량도 동일)은 $2 \cdot \frac{N-1}{N} M$입니다. GPU 수 $N$이 커져도 GPU 당 통신량이 $2M$ 미만으로 수렴해 대역폭 관점에서 최적이며, DDP 는 작은 텐서들을 버킷으로 묶어 커널 실행 지연까지 줄이고 역전파 계산과 통신을 겹칩니다.


    반면 중앙 GPU 0 이 나머지 $N-1$개 GPU 로부터 기울기 전체를 받아 평균한 뒤 다시 뿌리는 방식은 GPU 0 이 $(N-1)M$을 수신하고 $(N-1)M$을 송신해야 하므로 병목 대역폭 요구량이 $N$에 선형 비례합니다. $M=1\text{ GB}$, $N=8$을 대입하면 Ring All-Reduce 는 각 GPU 가 송신 $1.75\text{ GB}$, 수신 $1.75\text{ GB}$만 처리하는 반면, 중앙 집중 방식은 GPU 0 이 수신 $7\text{ GB}$, 송신 $7\text{ GB}$를 혼자 감당해 단방향 기준 4배($N/2$배) 큰 병목이 발생합니다.'
  maxScore: 10
- id: boost-dl-045-f2
  order: 2
  promptMd: 단일 GPU 학습 코드를 DDP 로 전환했더니 1) 학습 도중 프로세스가 멈추거나(hang) NCCL 타임아웃이 나고, 2) 오류 없이 끝난 실험에서도 검증 정확도가 단일 GPU 때보다 미세하게 떨어졌습니다. 각각을 유발하는 대표적 실무 원인과 해결책을 설명하세요.
  hintKo: rank 간 collective 호출 불일치와 조건부 그래프의 미사용 파라미터, 그리고 로컬 배치 기준 BatchNorm 과 검증 샘플러 패딩을 점검해 보세요.
  rubricKeywords:
  - rank 간 분기 불일치로 인한 collective 데드락
  - 미사용 파라미터가 역전파 훅 대기 유발
  - 소규모 로컬 배치의 BatchNorm 통계 왜곡과 SyncBatchNorm
  - 검증 DistributedSampler 중복 패딩의 지표 왜곡
  - 조기 종료·체크포인트 등 rank 간 제어 동기화
  modelAnswerKo: 'DDP 의 hang 과 NCCL 타임아웃은 대개 rank 간 collective 연산 불일치에서 비롯됩니다. 예를 들어 특정 rank 만 검증·조기 종료 조건을 만족해 학습 루프를 먼저 빠져나가면, 나머지 rank 는 다음 역전파의 all-reduce 에서 영원히 대기하게 됩니다. 또한 조건부 분기로 일부 파라미터가 순전파에 참여하지 않으면 해당 버킷의 리덕션이 끝나지 않아, 기본 설정에서는 다음 반복에 `Expected to have finished reduction in the prior iteration` 오류가 나거나 rank 마다 호출이 달라지면 대기·타임아웃이 생깁니다(`find_unused_parameters=True` 나 구조 수정이 필요합니다). 조기 종료 신호는 모든 rank 에 broadcast 로 공유하고, 체크포인트 저장은 rank 0 만 수행하되 collective 호출 순서를 일치시키며, 분기 그래프는 불필요한 미사용 파라미터를 제거하거나 `find_unused_parameters=True` 로 대응합니다.


    오류 없이 검증 정확도가 떨어지는 흔한 원인은 정규화 층과 검증 평가 로직입니다. 표준 `BatchNorm` 은 각 GPU 의 로컬 마이크로배치 통계만 쓰므로 GPU 수가 늘어 로컬 배치가 2~4개로 줄면 추정 분산이 커져 성능이 하락합니다. 이때는 rank 간 통계를 동기화하는 `SyncBatchNorm` 으로 변환하거나 배치 크기에 무관한 `LayerNorm`·`GroupNorm` 을 고려합니다. 또한 검증에 `DistributedSampler` 를 그대로 쓰면 데이터 길이를 GPU 수의 배수로 맞추려 앞쪽 샘플을 중복 패딩하므로, 샘플 ID 나 패딩 마스크로 복제분을 뺀 뒤 전역 정답 수와 유효 샘플 수를 합산해야 하며(rank 별 정확도를 샘플 수로 가중 평균해도 복제분은 그대로 남습니다) 데이터 증강 시드도 rank 별로 분리해 중복 변환을 피해야 합니다.'
  maxScore: 10
- id: boost-dl-045-f3
  order: 3
  promptMd: 노드당 GPU 8장(노드 내부 고대역폭 NVLink, 노드 간 상대적으로 느린 네트워크)인 4노드(총 32 GPU) 클러스터에서 단일 GPU 에 안 들어가는 거대 Transformer 를 학습하려 합니다. 텐서 병렬(TP), 파이프라인 병렬(PP), FSDP(ZeRO)를 노드 안팎에 어떻게 배치할지 통신 패턴과 파이프라인 버블 비율($p=4$, 마이크로배치 $m=12$)을 근거로 설명하세요.
  hintKo: 층마다 동기 all-reduce 가 필요한 기법과 스테이지 경계 점대점 통신만 하는 기법을 네트워크 계층(NVLink 대 노드 간 링크)에 매핑해 보세요.
  rubricKeywords:
  - TP는 층마다 빈번한 all-reduce로 노드 내부 NVLink에 배치
  - PP는 스테이지 경계 P2P 통신으로 노드 간 배치 적합
  - PP 유휴 버블 비율 (p-1)/(m+p-1) = 20% 계산
  - FSDP는 순전파·역전파 때 가중치 all-gather, 역전파 때 기울기 reduce-scatter 를 하고 이를 계산과 중첩
  - 3D 병렬 조합 시 메모리·통신·버블 트레이드오프 조정
  modelAnswerKo: '텐서 병렬(TP)은 어텐션과 MLP 층 내부의 행렬을 나누므로 모든 Transformer 층의 순전파·역전파마다 임계 경로 위에서 동기 all-reduce(또는 시퀀스 병렬 결합 시 reduce-scatter 와 all-gather)가 발생합니다. 통신 빈도와 지연 민감도가 매우 높으므로 느린 노드 간 링크에서는 층마다 하는 집합 통신 비용이 커지므로 고대역폭 NVLink 로 연결된 단일 노드 내부(예: 노드 내 TP=8 또는 TP=4)에 두는 것이 보통입니다. 반면 파이프라인 병렬(PP)은 층을 스테이지로 나누어 경계에서만 점대점(P2P)으로 활성값과 기울기를 주고받으므로 통신량이 적어 느린 노드 간 링크에 배치하기 유리합니다.


    다만 PP 는 워밍업·쿨다운 구간에서 GPU 가 노는 파이프라인 버블이 생깁니다. 표준 1F1B 스케줄에서 스테이지 수 $p=4$, 마이크로배치 $m=12$이면 전체 스텝 시간 대비 유휴 비율은 $\frac{p-1}{m+p-1} = \frac{3}{15} = 20\%$이며, 이를 줄이려면 $m$을 늘리거나 인터리브드 스케줄을 써야 합니다. 따라서 4노드 32 GPU 에서는 모델이 1노드 합산 메모리에 들어가면 노드 내 TP=8(또는 HSDP)과 노드 간 데이터 병렬·FSDP=4 조합이 버블 없이 통신을 계산과 겹칠 수 있어 효율적이며, 1노드 메모리를 초과할 때 노드 간에 PP 또는 FSDP 를 단계적으로 도입해 메모리·통신·버블 간 균형을 맞춥니다.'
  maxScore: 10
---

## 문제

GPU를 두개 다 쓰고 싶다. 방법은?

## 해설

Pytorch의 경우 `torch.nn.DataParallel`을 사용하여 여러 개의 GPU를 사용할 수 있다. 다만 PyTorch 문서는 한 노드 안에서도 `DataParallel` 대신 `DistributedDataParallel`(DDP)을 권한다. 아래 절차는 `DataParallel` 기준이고, DDP 는 보강에 정리했다.

- `torch.device`를 **cuda**로 설정한다.
- `nn.DataParallel`을 사용하여 모델을 감싼다.
- 모델을 `model.to(device)`를 사용하여 GPU로 보낸다.

**References**
- [OPTIONAL: DATA PARALLELISM - Pytorch Tutorials](https://pytorch.org/tutorials/beginner/blitz/data_parallel_tutorial.html)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

**`DataParallel` 의 한계**: 한 프로세스가 여러 스레드로 GPU 를 돌린다. 매 단계 GPU 0 이 모델을 다른 GPU 에 복제하고 출력과 기울기를 모으므로 GPU 0 에 메모리와 일이 몰리고, 파이썬 GIL 때문에 GPU 가 늘수록 효율이 떨어진다. 여러 노드로도 확장할 수 없다.

**`DistributedDataParallel`(DDP)**: GPU 마다 프로세스 하나를 띄워(`torchrun --nproc_per_node=2 train.py`) 각자 모델 사본을 갖고, `DistributedSampler` 로 데이터를 나눠 받는다. 역전파 중에 층별 기울기를 all-reduce 로 평균해 통신과 계산을 겹치므로 모든 GPU 의 가중치가 같게 유지된다.

```python
import os

import torch
import torch.distributed as dist
from torch.nn.parallel import DistributedDataParallel as DDP
from torch.utils.data.distributed import DistributedSampler

dist.init_process_group("nccl")                 # torchrun 이 rank·world size 를 환경 변수로 넘긴다
local_rank = int(os.environ["LOCAL_RANK"])
torch.cuda.set_device(local_rank)
model = DDP(model.to(local_rank), device_ids=[local_rank])
sampler = DistributedSampler(dataset)          # 에폭마다 sampler.set_epoch(epoch)
```

**모델이 GPU 한 장에 안 들어갈 때**: DDP 는 GPU 마다 모델 전체를 두므로 해결하지 못한다. 가중치·기울기·옵티마이저 상태를 나눠 저장하는 FSDP(ZeRO), 층 안의 행렬을 나누는 텐서 병렬, 층을 나누는 파이프라인 병렬을 쓴다.

**유효 배치**: GPU 2개에 GPU 당 배치 32 면 유효 배치는 64 다. 학습률을 함께 조정한다.
