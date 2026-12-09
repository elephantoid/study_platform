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
  - global batch와 손실 축약·학습률 확인
  - 데이터 샤딩과 순위별 수치 상태 확인
  - 재현 가능한 최소 실패 사례와 안전한 복구
  criteria:
  - id: c1
    desc: 동일 체크포인트·배치로 1GPU, DDP 1프로세스, 다중 GPU를 단계적으로 비교한다
    points: 2
  - id: c2
    desc: global batch 증가, 학습률 스케일, loss mean/sum 및 gradient accumulation의 나눗셈을 확인한다
    points: 3
  - id: c3
    desc: DistributedSampler, set_epoch, 패딩·중복 표본과 BatchNorm 통계 차이를 확인한다
    points: 2
  - id: c4
    desc: rank별 첫 non-finite 값과 문제 배치를 기록하고 마지막 정상 체크포인트에서 보수적으로 재개한다
    points: 3
  deductions:
  - desc: 원인을 격리하지 않고 학습률·정밀도·데이터를 동시에 바꾼다
    points: -2
  modelAnswerKo: '먼저 같은 체크포인트와 고정된 배치로 단일 GPU, DDP 한 프로세스, 여러 프로세스를 차례로 실행해 DDP 래핑 자체와 통신·샤딩의 영향을 분리합니다. 각 단계에서 로짓, loss, gradient norm을 몇 step 비교하고 최초로 달라지는 지점을 찾습니다.


    8GPU에서 GPU당 배치가 같다면 global batch는 8배이고 epoch당 update 수는 줄어듭니다. 학습률을 그대로 둘지 스케일할지 검증해야 하며, loss를 이미 mean으로 계산한 뒤 world size로 또 나누거나 accumulation step 수로 나누지 않는 실수를 점검합니다. 반대로 sum loss를 나누지 않으면 기울기가 커집니다. DistributedSampler가 rank별 표본을 올바르게 나누는지, 매 epoch set_epoch를 호출하는지, 패딩으로 중복된 표본과 작은 per-rank BatchNorm 통계가 영향을 주는지도 봅니다.


    mixed precision이면 rank별 loss scale, 첫 inf·NaN이 난 층, 입력 ID를 모두 기록합니다. 모든 rank가 같은 step에서 유한성 검사를 통과한 뒤 업데이트하도록 하고, 실패한 optimizer step은 건너뜁니다. 이미 오염된 optimizer 상태를 계속 쓰지 않고 마지막 정상 체크포인트에서 더 낮은 학습률이나 bf16, gradient clipping 같은 한 가지 변경으로 재개합니다. 문제 배치를 보존한 최소 재현 사례와 1GPU/DDP 수치 허용 오차 테스트를 회귀 검사로 남깁니다.'
status: draft
generation:
  by: claude-code
  model: claude-sonnet-5-5
  at: '2026-12-10'
followUps:
- id: io-mle-q02-f1
  order: 1
  promptMd: DDP에서 loss를 각 rank의 배치 평균으로 계산하면 all-reduce 뒤 gradient가 global batch 평균과 같아지는 이유를 설명하세요. 샘플 수가 rank마다 다르면 무엇이 달라지나요?
  hintKo: DDP는 각 rank의 기울기를 더한 뒤 world size로 평균합니다.
  rubricKeywords:
  - 동일 local batch면 rank 평균의 평균이 global 평균
  - DDP gradient all-reduce 평균
  - 불균등 샘플 수에서는 평균의 평균이 편향
  - 샘플 수 가중 합과 전체 개수로 나눔
  - 마지막 불완전 배치 처리
  modelAnswerKo: '각 rank가 같은 수의 샘플에 대한 평균 loss를 미분하면 local gradient도 local 평균입니다. DDP가 이 gradient들을 합쳐 world size로 나누므로 동일한 크기의 local batch들을 합친 global batch 평균과 같습니다. 하지만 rank별 유효 샘플 수가 다르면 평균의 평균은 작은 rank에도 같은 가중치를 주어 global 평균과 달라집니다. 이때는 local loss 합과 유효 샘플 수를 사용해 전체 합을 전체 개수로 나누도록 가중해야 하며, 마지막 불완전 배치를 drop하거나 패딩했다면 중복·마스크 처리도 일관되게 해야 합니다.'
  maxScore: 10
- id: io-mle-q02-f2
  order: 2
  promptMd: 한 rank에서만 NaN이 생겼는데 다른 rank가 optimizer step을 진행하면 왜 위험하며, 장애를 모든 rank에 어떻게 전파해야 하나요?
  hintKo: 파라미터와 optimizer 상태가 rank 사이에서 같아야 다음 all-reduce가 의미가 있습니다.
  rubricKeywords:
  - rank 간 파라미터·상태 불일치
  - non-finite 플래그 all-reduce
  - 어느 rank든 실패하면 모든 rank가 step 건너뜀
  - AMP scaler 상태 일관성
  - 문제 rank·배치 로깅
  modelAnswerKo: 'DDP는 backward 중 gradient를 all-reduce하므로 gradient에 생긴 inf·NaN은 보통 모든 rank로 퍼지고, AMP scaler도 그 값을 보고 모든 rank에서 같은 step을 건너뜁니다. 위험한 경우는 rank별 local loss만 보고 backward나 step 여부를 따로 정하거나, all-reduce되지 않는 상태(BatchNorm 버퍼, 자체 통계)에서 NaN이 생길 때입니다. 한 rank만 업데이트를 건너뛰거나 반대로 진행하면 파라미터와 모멘텀 같은 optimizer 상태가 rank마다 달라집니다. 이후 동일한 gradient를 평균해도 서로 다른 모델에 적용되어 학습 상태가 더 망가지거나 collective 호출 순서가 어긋나 멈출 수 있습니다. 각 rank가 gradient와 loss의 유한성을 검사해 실패 플래그를 만들고, 플래그를 all-reduce해 하나라도 실패하면 모든 rank가 같은 optimizer step과 scaler update를 건너뜁니다. 동시에 rank, 데이터 ID, 층별 통계를 기록해 문제 배치를 재현합니다.'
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
  modelAnswerKo: '부동소수점 덧셈은 결합법칙이 성립하지 않고 all-reduce의 합산 순서와 배치 순서도 달라지므로 비트 동일성은 보통 기대하지 않습니다. 먼저 고정 배치의 짧은 실행에서 로짓, loss, gradient를 dtype에 맞는 절대·상대 허용 오차로 비교해 즉시 큰 발산이 없는지 봅니다. 장기 학습은 같은 step 수와 유효 배치 조건에서 곡선과 최종 지표를 여러 시드의 분포로 비교합니다. 결정론 알고리즘과 고정 순서를 켜면 디버깅에는 도움이 되지만 성능 저하가 있어 상시 운영 설정과 분리합니다.'
  maxScore: 10
---

## 문제

같은 모델이 단일 GPU에서는 안정적으로 학습되지만 GPU당 배치를 유지한 8GPU DDP에서는 몇백 step 뒤 일부 rank에서 NaN이 나고 검증 성능도 다릅니다. 원인을 어떤 순서로 격리하고, 무엇을 계측하며, 학습을 어떻게 안전하게 복구하고 재발을 막겠습니까?
