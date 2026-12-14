---
id: boost-dl-044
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
  by: antigravity
  model: rule-based/extract_interview@1 + gemini-4-neon
  at: '2026-12-10'
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  reasons:
  - 'P1 followUps[0]·[1]·[2]: LayerNorm·Softmax 는 원소별이 아닌 리덕션, N/3 은 이상적 상한, 동기화 원인은 GPU 값 읽기, GQA 와 PagedAttention 효과 구분. 반영: 소유자 수정(fix/mle-gemini-boost-2)'
  at: '2026-12-14'
followUps:
- id: boost-dl-044-f1
  order: 1
  promptMd: GPU는 CPU보다 연산 성능(FLOPS)과 메모리 대역폭이 모두 높지만, 실제 딥러닝 커널이 항상 연산기를 100% 활용하지는 못합니다. 루프라인 모델(Roofline model)과 연산 강도(Arithmetic Intensity)를 수식으로 정의하고, 큰 행렬 곱셈(GEMM)과 원소별·정규화 연산(ReLU 같은 원소별 연산, LayerNorm·Softmax 같은 축 리덕션 연산)이 각각 어느 영역에 속하며 어떻게 최적화하는지 설명하세요.
  hintKo: 메모리에서 1바이트를 옮길 때 수행하는 부동소수점 연산 수와 하드웨어의 릿지 포인트(ridge point)를 비교하세요.
  rubricKeywords:
  - 연산 강도 = 부동소수점 연산량 / 메모리 전송 바이트 수
  - 달성 성능은 최대 FLOPS와 연산 강도 곱하기 대역폭의 최솟값
  - 대형 GEMM은 타일링 재사용으로 연산 강도가 커 compute-bound
  - 원소별·정규화 연산은 재사용이 적어 memory-bound
  - 커널 퓨전과 FlashAttention으로 HBM 왕복 횟수 축소
  modelAnswerKo: '루프라인 모델에서 연산 강도(Arithmetic Intensity)는 총 부동소수점 연산량 $W$를 메인 메모리(HBM)에서 이동한 바이트 수 $Q$로 나눈 $I = W / Q$($\text{FLOP/Byte}$)로 정의합니다. GPU의 최대 연산량이 $P_{\text{peak}}$, 메모리 대역폭이 $B_{\text{mem}}$일 때 달성 가능한 이론 최대 성능은 $P = \min(P_{\text{peak}}, I \cdot B_{\text{mem}})$이며, 두 영역의 경계인 릿지 포인트(ridge point)는 $I^* = P_{\text{peak}} / B_{\text{mem}}$입니다. $I < I^*$이면 데이터가 연산기 공급을 따라가지 못하는 memory-bound, $I \ge I^*$이면 연산기 자체가 한계인 compute-bound 상태가 됩니다.


    크기 $N \times N$ FP16 행렬 곱셈(GEMM)은 연산량이 약 $2N^3$ FLOPs인 반면 최소 HBM 입출력은 약 $6N^2$ 바이트이므로, 온칩 SRAM 타일링으로 데이터를 재사용해 HBM 입출력을 이 최소치에 가깝게 줄이면 연산 강도가 최대 $I \approx N/3$까지 커져 대형 행렬에서는 compute-bound에 도달합니다. 반대로 ReLU, LayerNorm, Softmax 같은 원소별·축소 연산은 요소당 연산이 몇 차례에 불과해 $I = O(1) \ll I^*$인 전형적 memory-bound 연산입니다. 따라서 중간 텐서를 HBM에 쓰지 않고 레지스터·SRAM 안에서 연속 처리하는 커널 퓨전(kernel fusion)이나 FlashAttention을 적용해 HBM 전송량 $Q$를 줄이는 것이 핵심 최적화 전략입니다.'
  maxScore: 10
- id: boost-dl-044-f2
  order: 2
  promptMd: GPU를 도입했는데도 학습이나 추론이 기대보다 훨씬 느리거나 오히려 CPU보다 느려지는 대표적 병목 원인을 3가지 이상 제시하고, 프로파일링 도구로 각 병목을 어떻게 판별하며 실무에서 어떻게 해결하는지 설명하세요.
  hintKo: PCIe 데이터 전송, 커널 실행 오버헤드, CPU-GPU 암묵적 동기화, 데이터 로더 기아 상태를 타임라인 관점에서 생각하세요.
  rubricKeywords:
  - 소규모 텐서·배치에서 PCIe 전송과 커널 런치 오버헤드 지배
  - CPU 데이터 전처리·I/O 병목으로 GPU 연산기 유휴 상태 발생
  - .item() 등 암묵적 호스트 동기화가 비동기 파이프라인 차단
  - 프로파일러 타임라인에서 GPU 공백·memcpy·SM 점유율로 원인 판별
  - pin_memory·비동기 프리페치·CUDA Graphs·torch.compile 적용
  modelAnswerKo: 'GPU가 느려지는 대표적 원인은 첫째, 배치 크기나 모델이 너무 작아 실제 연산 시간보다 호스트-디바이스 간 PCIe 복사 비용과 마이크로초 단위의 CUDA 커널 런치 오버헤드가 더 큰 경우입니다. 둘째, CPU의 데이터 로딩·디코딩·증강이 느려 GPU가 다음 배치를 기다리며 유휴 상태(data starvation)에 빠지는 경우입니다. 셋째, 학습 루프 안에서 `.item()`, `.cpu()`, GPU 텐서 값을 읽어 하는 조건 분기 등으로 암묵적 CPU-GPU 동기화가 매 스텝 발생하면서(프로파일러의 CPU 타임라인에서 이런 호출이 GPU 공백과 맞물리는지 보면 데이터 로더 지연과 구별됩니다) 비동기 커널 큐가 끊어지는 경우입니다. 이 밖에도 동적 메모리 할당 파편화나 배치 크기 1의 자기회귀 디코딩처럼 연산 강도가 극도로 낮은 워크로드도 GPU 활용률을 크게 떨어뜨립니다.


    진단에는 PyTorch Profiler나 NVIDIA Nsight Systems의 타임라인 뷰를 사용합니다. GPU 스트림에 긴 빈 구간이 반복되면 CPU 병목이나 커널 런치 지연, `cudaMemcpy` 비중이 크면 데이터 전송 병목, 커널은 꽉 찼는데 SM 연산 활용률은 낮고 DRAM 대역폭만 포화되면 memory-bound로 판별합니다. 해결책으로 `pin_memory`와 `non_blocking=True` 비동기 프리페치 및 다중 워커 로더로 입력 병목을 해소하고, 불필요한 호스트 동기화를 제거하며, 작은 커널이 많은 추론·학습 구간에는 CUDA Graphs와 `torch.compile` 기반 커널 퓨전을 적용해 런치 오버헤드와 메모리 왕복을 줄입니다.'
  maxScore: 10
- id: boost-dl-044-f3
  order: 3
  promptMd: FP16 Tensor Core 최대 연산량이 $300\text{ TFLOPS}$이고 HBM 대역폭이 $2\text{ TB/s}$인 GPU에서, 7B(70억 파라미터, FP16 가중치 14 GB) 트랜스포머 모델을 배치 크기 $B=1$과 $B=256$으로 각각 자기회귀 디코딩(토큰 1개 스텝 생성, 짧은 문맥 가정으로 KV 캐시 전송 무시)할 때의 연산 강도와 스텝당 최소 이론 지연 시간을 계산하세요. 이를 바탕으로 디코딩 단계의 지연과 처리량을 개선하는 실무 전략을 제시하세요.
  hintKo: GPU의 릿지 포인트를 먼저 구하고 가중치 1회 읽기로 배치 크기만큼 토큰을 처리할 때의 연산 강도를 비교하세요.
  rubricKeywords:
  - GPU 릿지 포인트는 150 FLOP/Byte
  - B=1은 연산 강도 약 1로 memory-bound, 최소 지연 약 7 ms
  - B=256은 연산 강도 약 256으로 compute-bound, 최소 지연 약 11.95 ms
  - 연속 배칭으로 가중치 읽기를 공유해 처리량 대폭 향상
  - 가중치 양자화·투기적 디코딩·프리필-디코드 분리로 지연과 효율 최적화
  modelAnswerKo: '주어진 GPU의 릿지 포인트는 $I^* = (300 \times 10^{12}) / (2 \times 10^{12}) = 150\text{ FLOP/Byte}$입니다. $N_p = 7 \times 10^9$ 파라미터의 FP16 가중치 크기는 $M = 2N_p = 14\text{ GB}$이고, 토큰 1개의 선형 연산량은 약 $2N_p = 1.4 \times 10^{10}$ FLOPs입니다. 배치 크기 $B$로 한 스텝을 처리할 때 가중치는 HBM에서 한 번만 읽어 $B$개 토큰에 재사용하므로(짧은 문맥에서 KV 캐시 무시), 연산 강도는 $I(B) \approx (2BN_p)/(2N_p) = B\text{ FLOP/Byte}$가 됩니다. 따라서 $B=1$이면 $I=1 \ll 150$으로 극심한 memory-bound가 되어 연산 시간($0.047\text{ ms}$) 대신 가중치 읽기 시간 $14\text{ GB}/(2\text{ TB/s}) = 7\text{ ms}$가 최소 지연이 됩니다. 반면 $B=256$이면 $I=256 > 150$으로 compute-bound로 전환되며, 최소 스텝 지연은 $(256 \times 1.4 \times 10^{10})/(3 \times 10^{14}) \approx 11.95\text{ ms}$로 약 1.7배만 늘면서 처리량은 초당 약 143토큰에서 약 21,400토큰으로 급증합니다.


    실무에서 디코딩 처리량을 높이려면 연속 배칭(continuous batching)으로 유효 배치 $B$를 릿지 포인트 근처까지 키워 가중치 읽기 비용을 분산해야 합니다. 단일 요청 지연(TPOT) 자체를 줄이려면 INT8·INT4 가중치 양자화로 HBM 전송량을 절반 또는 4분의 1로 축소하거나, 작은 초안 모델이 만든 여러 토큰을 한 번에 검증해 연산 강도를 높이는 투기적 디코딩(speculative decoding)을 적용합니다. 또한 긴 문맥과 큰 배치에서는 KV 캐시 읽기가 새로운 메모리 병목이 되므로 GQA로 토큰당 KV 데이터량을 줄이고 PagedAttention으로 블록 단위 할당·공유를 해 단편화와 중복 저장을 줄이며, compute-bound인 프리필과 memory-bound인 디코딩을 별도 풀로 분리(prefill-decode disaggregation)해 자원 간섭을 막습니다.'
  maxScore: 10
---

## 문제

딥러닝할 때 GPU를 쓰면 좋은 이유는?

## 해설

GPU(Graphics Processing Unit)은 부동 소수점 연산을 수행하는 많은 코어가 있어 수 많은 연산을 **병렬처리**할 수 있다. 또한 CPU보다 더 큰 메모리 대역폭을 가지고 있기 때문에 **큰 데이터를 더 효율적으로 빠르게 처리**할 수 있다.

> 메모리 대역폭(Memory Bandwidth)란 메모리가 처리할 수 있는 초당 데이터양을 뜻한다.

**References**
- [What is a GPU and do you need one in Deep Learning? - towards data science](https://towardsdatascience.com/what-is-a-gpu-and-do-you-need-one-in-deep-learning-718b9597aa0d)
