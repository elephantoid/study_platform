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
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-07'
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
