---
id: io-mle-q02
topicId: deep-learning
sourceId: interview-original
type: open
difficulty: advanced
roles:
- mle
- rs
reviewTarget:
  cardId: boost-dl-019
rubric:
  mustHave:
  - 단일 GPU와 다중 GPU의 차이를 한 번에 하나씩 격리
  - global batch 증가에 따른 학습률·스케줄과 손실 축약 확인
  - 데이터 샤딩과 rank별 수치 상태 확인
  - 재현 가능한 최소 실패 사례와 안전한 복구
  criteria:
  - id: c1
    desc: 같은 global batch 로 1GPU, DDP 1프로세스, 다중 GPU 를 먼저 비교하고, 그다음 GPU당 배치를 유지한 global batch 증가 효과를 따로 확인한다
    points: 2
    probeKo: "원인을 좁히기 위해 처음에 어떤 비교 실험부터 하겠습니까? 무엇을 같게 두고 무엇을 바꾸나요?"
  - id: c2
    desc: global batch 8배에 맞춘 학습률 스케일·warmup과 step 기반 스케줄, loss mean/sum 및 gradient accumulation의 나눗셈을 확인한다
    points: 3
    probeKo: "장비 수를 8배로 늘리면서 최적화 설정 쪽에서는 무엇을 점검하겠습니까?"
  - id: c3
    desc: DistributedSampler·set_epoch, rank별 불량 배치(유효 토큰 0개 등), BatchNorm 로컬 통계와 검증 지표의 rank 간 집계를 확인한다
    points: 2
    probeKo: "데이터 공급이나 장비마다 따로 계산되는 값 쪽에서는 무엇을 의심하겠습니까?"
  - id: c4
    desc: rank별 첫 non-finite 값과 문제 배치를 기록하고, 모델·optimizer·scheduler·scaler 상태를 함께 복원해 재개하며 최소 재현과 회귀 검사를 남긴다
    points: 3
    probeKo: "NaN이 난 뒤 학습을 안전하게 이어 가려면 무엇을 남기고 어떻게 재개하겠습니까?"
  deductions:
  - desc: 원인을 격리하지 않고 학습률·정밀도·데이터를 동시에 바꾼다
    points: -2
  modelAnswerKo: '먼저 같은 체크포인트와 같은 샘플로 구성한 global batch 로 단일 GPU, DDP 한 프로세스, 여러 프로세스를 차례로 실행해 DDP 래핑 자체와 통신·샤딩의 영향을 분리하고, 그다음 GPU당 배치를 유지해 global batch 증가 효과를 따로 봅니다. 각 단계에서 로짓, loss, gradient norm을 몇 step 비교하고 최초로 달라지는 지점을 찾습니다.


    GPU당 배치가 같으므로 global batch는 8배이고 epoch당 update 수는 대략 1/8입니다(정확한 값은 rank별 로더 길이로 계산). 학습률을 선형으로 키웠다면 warmup이 충분한지, step 기준 스케줄러가 줄어든 step 수에 맞는지 확인합니다. 몇백 step 무렵 warmup이 끝나며 발산하는 패턴이 흔합니다. DDP가 이미 평균을 내는데 loss를 world size로 또 나눠 기울기가 1/8로 줄어드는 실수나, 반대로 gradient accumulation에서 mean loss를 누적 step 수로 나누지 않아 기울기가 커지는 실수도 점검합니다. 같은 step에 8배 많은 데이터를 보므로 특정 rank가 유효 토큰 0개인 배치(0/0)나 이상치 샘플을 더 일찍 만날 수 있습니다. DistributedSampler와 set_epoch, SyncBatchNorm 없이 rank별 로컬 통계를 쓰는 BatchNorm, 검증에서 패딩 중복 제거와 rank 간 지표 집계가 맞는지도 봅니다.


    mixed precision이면 rank별 loss scale, 첫 inf·NaN이 난 층, 입력 ID를 기록합니다. 모든 rank를 같은 마지막 정상 체크포인트로 되돌려 모델뿐 아니라 optimizer·scheduler·scaler 상태와 데이터 위치까지 복원한 뒤, 학습률·warmup 조정, bf16, gradient clipping 중 한 가지만 바꿔 재개하고, 불량 배치가 원인이면 분모 clamp나 데이터 필터링을 함께 넣어 같은 step 재발을 막습니다. 문제 배치를 담은 최소 재현 사례와 1GPU/DDP 수치 비교 테스트를 회귀 검사로 남깁니다.'
status: draft
generation:
  by: claude-code
  model: claude-sonnet-5-5
  at: '2026-12-10'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - '이전 Gemini·codex 검수 지적 반영 뒤 재검수: 지적 없음'
  at: '2026-12-14'
followUps:
- id: io-mle-q02-f1
  order: 1
  promptMd: DDP에서 loss를 각 rank의 배치 평균으로 계산하면 all-reduce 뒤 gradient가 global batch 평균과 같아지는 이유를 설명하세요. 샘플 수가 rank마다 다르면 무엇이 달라지나요?
  hintKo: DDP는 각 rank의 기울기를 더한 뒤 world size로 평균합니다.
  rubricKeywords:
  - 동일 local batch면 rank 평균의 평균이 global 평균
  - DDP gradient all-reduce 평균
  - 불균등 샘플 수에서는 평균의 평균이 편향
  - 전체 유효 샘플 수로 나누고 world size를 곱해 DDP 평균을 상쇄
  - 마지막 불완전 배치 처리
  modelAnswerKo: '각 rank가 같은 수의 샘플에 대한 평균 loss를 미분하면 local gradient도 local 평균입니다. DDP가 backward 중 이 gradient들을 all-reduce로 합쳐 world size $W$로 나누므로, 크기가 같은 local batch들을 합친 global batch 평균과 같아집니다.


    rank별 유효 샘플 수 $n_r$가 다르면 평균의 평균은 작은 rank에도 같은 가중치를 주어 global 평균과 달라집니다. 전체 개수 $N=\sum_r n_r$를 all-reduce로 구한 뒤 각 rank의 loss를 $(\text{local sum}/N)\times W$로 만들어야 DDP의 $1/W$ 평균을 거쳐 $\frac{1}{N}\sum_i\nabla\ell_i$가 됩니다. $W$를 곱하지 않으면 기울기가 $W$배 작아집니다. 마지막 불완전 배치를 drop하거나 패딩했다면 중복·마스크 처리도 일관되게 해야 합니다.'
  maxScore: 10
- id: io-mle-q02-f2
  order: 2
  promptMd: 한 rank에서만 NaN이 생겼는데 다른 rank가 optimizer step을 진행하면 왜 위험하며, 장애를 모든 rank에 어떻게 전파해야 하나요?
  hintKo: 파라미터와 optimizer 상태가 rank 사이에서 같아야 다음 all-reduce가 의미가 있습니다.
  rubricKeywords:
  - 일부 rank만 backward를 건너뛰면 collective 불일치로 멈춤
  - optimizer step만 일부 rank가 건너뛰면 파라미터·상태 불일치
  - non-finite 플래그 all-reduce 후 모든 rank가 함께 step 건너뜀
  - GradScaler update는 건너뛰지 않고 모든 rank가 같은 scale로 호출
  - 문제 rank·배치 로깅
  modelAnswerKo: 'DDP는 backward 중 gradient를 all-reduce하므로 gradient에 생긴 inf·NaN은 보통 모든 rank로 퍼지고, GradScaler도 모든 rank에서 같은 판단을 내립니다. 위험한 경우는 rank별 local loss만 보고 판단할 때입니다. 일부 rank만 backward를 건너뛰면 다른 rank의 all-reduce와 짝이 맞지 않아 학습이 멈추고, backward는 했지만 일부 rank만 optimizer step을 건너뛰면 파라미터와 모멘텀 같은 상태가 rank마다 달라집니다. all-reduce되지 않는 BatchNorm 버퍼나 자체 통계에서 NaN이 생겨도 rank 간 상태가 어긋납니다.


    모든 rank가 backward까지 수행한 뒤 loss와 unscale된 gradient의 유한성 실패 플래그를 all-reduce(MAX)로 모아, 하나라도 실패하면 모든 rank가 함께 optimizer step을 건너뜁니다. 이때 GradScaler의 update는 건너뛰지 않습니다. update가 불려야 loss scale이 줄고 다음 step을 위한 상태가 초기화됩니다. 다만 인자 없는 update()는 rank별 로컬 gradient의 inf 여부만 보고 scale을 조정하므로, 일부 rank만 실패해 함께 step을 건너뛸 때는 백오프 계수를 곱한 같은 new_scale을 update(new_scale)에 넘겨 모든 rank의 loss scale을 같게 유지하고, 성장 카운터를 포함한 scaler 상태도 rank 간에 맞춥니다. gradient accumulation 중에는 scale을 고정하고 마지막 동기화 backward 뒤 unscale을 한 번만 해 검사합니다. 동시에 rank, 데이터 ID, 층별 통계를 기록해 문제 배치를 재현합니다.'
  maxScore: 10
- id: io-mle-q02-f3
  order: 3
  promptMd: 1GPU와 8GPU의 최종 가중치가 비트 단위로 같지 않으면 구현 버그인가요? 무엇을 어느 허용 오차로 비교해야 하나요?
  hintKo: 부동소수점 덧셈 순서와 데이터 순서가 바뀌면 작은 차이가 누적됩니다.
  rubricKeywords:
  - 부동소수점 비결합성과 collective 순서
  - 비트 동일성은 일반적으로 기대하지 않음
  - 짧은 구간의 로짓·loss·gradient 상대·절대 오차
  - 학습 곡선과 여러 시드 분포 비교
  - 결정론 옵션의 성능 비용
  modelAnswerKo: '부동소수점 덧셈은 결합법칙이 성립하지 않고 all-reduce의 합산 순서와 배치 순서도 달라지므로 비트 동일성은 보통 기대하지 않습니다. 먼저 dropout을 끄고 같은 global batch를 맞춘 1~수 step 실행에서 로짓, loss, gradient를 비교합니다. 허용 오차는 경험적으로 fp32(TF32 비활성)면 상대 오차 $10^{-5}$ 안팎, fp16이면 $10^{-3}$, bf16이면 $10^{-2}$ 수준을 출발점으로 삼되 0 근처 값을 위해 각 텐서의 크기에 맞는 절대 오차 atol 도 함께 두고, Ampere 이후 GPU에서는 TF32가 켜져 있으면 fp32도 오차가 커진다는 점을 감안합니다.


    장기 학습은 같은 step 수와 유효 배치 조건에서 곡선과 최종 지표를 여러 시드의 분포로 비교합니다. 결정론 알고리즘과 고정 순서를 켜면 디버깅에는 도움이 되지만 성능 저하가 있어 상시 운영 설정과 분리합니다.'
  maxScore: 10
---

## 문제

같은 모델이 단일 GPU에서는 안정적으로 학습되지만 GPU당 배치를 유지한 8GPU DDP에서는 몇백 step 뒤 일부 rank에서 NaN이 나고 검증 성능도 다릅니다. 원인을 어떤 순서로 격리하고, 무엇을 계측하며, 학습을 어떻게 안전하게 복구하고 재발을 막겠습니까?
