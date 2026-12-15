---
id: boost-dl-028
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
  - '재검수: 이전 지적(P0 BN 추론 통계, P1 Post-LN 기울기) 해결 확인'
  - 'P2 followUps[2]: 루브릭과 모범답안의 흔한 실수 초점이 다름. 반영: 소유자 수정(fix/mle-gemini-rest)'
  at: '2026-12-15'
followUps:
- id: boost-dl-028-f1
  order: 1
  promptMd: 배치 크기가 2 인 학습(큰 이미지 분할 모델 등)에서 배치 정규화가 잘 동작하지 않는 이유는 무엇이고, 대안은 무엇인가요?
  hintKo: 샘플 두 개로 구한 평균과 분산이 얼마나 정확한지, 학습과 추론 통계의 차이를 생각해 보세요.
  rubricKeywords:
  - 작은 배치의 평균·분산 추정이 부정확하고 잡음이 큼
  - 학습(배치 통계)과 추론(이동 평균) 불일치
  - 레이어 정규화·그룹 정규화는 배치 축을 쓰지 않음
  - 여러 GPU 의 통계를 모으는 동기화 BN
  - 그래디언트 누적은 BN 통계 문제를 해결하지 못함
  modelAnswerKo: '배치 정규화는 배치 안의 샘플로 평균과 분산을 추정하는데, 샘플이 두 개면 추정이 매우 부정확하고 매 단계 크게 흔들려 학습이 불안정해집니다. 또 학습 때 쓰는 배치 통계와 추론 때 쓰는 이동 평균이 크게 달라 성능이 떨어집니다.


    대안은 배치 축을 쓰지 않는 정규화입니다. 그룹 정규화는 한 샘플 안에서 채널을 몇 묶음으로 나눠 정규화하고, 레이어 정규화는 한 샘플의 모든 피처로 정규화하므로 배치 크기와 무관합니다. 여러 GPU 를 쓴다면 GPU 간 통계를 모으는 동기화 배치 정규화로 실질 배치를 키울 수 있습니다. 그래디언트 누적은 기울기만 모을 뿐 각 순전파의 배치 통계는 여전히 작은 배치로 계산되므로 이 문제를 풀지 못합니다.'
  maxScore: 10
- id: boost-dl-028-f2
  order: 2
  promptMd: 트랜스포머는 왜 배치 정규화 대신 레이어 정규화를 쓰나요? Pre-LN 과 Post-LN 의 차이도 말하세요.
  hintKo: 가변 길이 시퀀스와 패딩, 그리고 학습 때 배치 통계와 추론 때 이동 평균이 얼마나 어긋나는지 생각해 보세요.
  rubricKeywords:
  - 가변 길이·패딩 때문에 배치·위치별 통계가 불안정
  - 학습 배치 통계와 추론 이동 평균의 불일치가 큼
  - 레이어 정규화는 토큰마다 피처 축으로 정규화해 배치와 무관
  - 'Post-LN: 잔차 더한 뒤 정규화, 깊으면 워밍업 없이 불안정'
  - 'Pre-LN: 서브층 입력을 정규화, 잔차 경로가 깨끗해 학습 안정적'
  - RMSNorm 도 널리 씀
  modelAnswerKo: '시퀀스는 길이가 제각각이고 패딩이 섞여 있어, 배치와 위치에 걸친 통계가 불안정하고 패딩이 통계를 오염시킵니다. 추론 때 배치 정규화는 배치 통계가 아니라 학습 중 쌓은 이동 평균을 쓰므로 한 토큰씩 생성해도 동작은 하지만, 길이와 패딩에 따라 흔들리는 학습 배치 통계와 이동 평균이 크게 어긋나 학습과 추론의 동작이 달라집니다. 레이어 정규화는 각 토큰의 피처 벡터 안에서 평균과 분산을 구하므로 배치 크기, 길이, 학습과 추론의 차이에 영향을 받지 않습니다.


    원래 트랜스포머는 서브층 출력에 잔차를 더한 뒤 정규화하는 Post-LN 이었는데, 학습 초기에 출력층 가까운 파라미터의 기울기가 커서 학습률 워밍업 없이는 불안정했습니다. 서브층 입력을 정규화하고 잔차는 그대로 더하는 Pre-LN 은 잔차 경로로 기울기가 깨끗하게 흘러 학습이 안정적이라 최근 대형 모델의 기본입니다. 평균을 빼지 않고 크기만 맞추는 RMSNorm 도 많이 씁니다.'
  maxScore: 10
- id: boost-dl-028-f3
  order: 3
  promptMd: 미세조정할 때 사전학습 모델의 배치 정규화 층을 어떻게 다뤄야 하나요? 데이터가 적을 때 흔한 실수는 무엇인가요?
  hintKo: 이동 평균 통계가 새 데이터의 작은 배치로 덮어쓰이면 무슨 일이 생기는지 보세요.
  rubricKeywords:
  - 작은 새 데이터 배치로 이동 평균이 덮어쓰여 사전학습 통계 손상
  - BN 층을 eval 모드로 고정(통계 동결)
  - γ·β 만 학습하거나 함께 동결
  - 가중치 동결만으로는 train 모드 BN 통계 갱신이 안 멈추고, 검증 때 eval 누락 시 점수 흔들림
  - 도메인 차이가 크고 데이터가 충분하면 통계 재추정
  modelAnswerKo: '데이터가 적어 배치가 작은 상태로 학습 모드에서 미세조정하면, 사전학습 때 큰 데이터로 쌓은 이동 평균과 분산이 새 데이터의 작고 잡음 많은 배치 통계로 덮어쓰여 성능이 오히려 떨어집니다. 그래서 흔히 BN 층을 eval 모드로 고정해 통계를 동결하고, 스케일 γ 와 이동 β 만 학습하거나 그것도 함께 동결합니다.


    흔한 실수는 모델 전체에 train 모드를 켜 둔 채 일부 층만 동결했다고 생각하는 것입니다. 가중치를 동결해도 BN 통계는 train 모드에서 계속 바뀝니다. 반대로 새 도메인이 사전학습 데이터와 크게 다르고 데이터가 충분하다면 통계를 다시 추정하는 편이 낫습니다. 어느 쪽이든 검증은 eval 모드로 합니다. 검증 때 eval 전환을 빼먹으면 배치 통계가 쓰여 같은 모델의 검증 점수가 배치 구성에 따라 흔들립니다.'
  maxScore: 10
---

## 문제

Batch Normalization의 효과는?

## 해설

![배치 정규화(Batch Normalization) 수식](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/batch-normalization-formula.png)

배치 정규화(Batch Normalization)은 학습 시 **미니배치 단위로 입력의 분포가 평균이 0, 분산이 1이 되도록 정규화**한다. 더불어 $\gamma$로 스케일과 $\beta$로 이동 변환을 수행한다. 이렇게 배치 정규화를 사용하면 다음과 같은 효과를 얻을 수 있다.

- `장점 1` 기울기 소실/폭발 문제가 해결되어 큰 학습률을 설정할 수 있어 학습속도가 빨라진다.
- `장점 2` 항상 입력을 정규화시키기 때문에 가중치 초깃값에 크게 의존하지 않아도 된다.
- `장점 3` 자체적인 규제(Regularization) 효과가 있어 Dropout이나 Weight Decay와 같은 규제 방법을 사용하지 않아도 된다.

**References**
- [Batch Normalization - Steve-Lee's Deep Insight](https://deepinsight.tistory.com/116)
- [Understanding Batch Normalization for Neural Networks - towards data science](https://towardsdatascience.com/understanding-batch-normalization-for-neural-networks-1cd269786fa6)
- [Batch Normalization - 라온 피플](https://m.blog.naver.com/laonple/220808903260)
- [[Deep Learning] Batch Normalization (배치 정규화) - 꾸준희](https://eehoeskrap.tistory.com/430)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **학습과 추론의 차이**: 학습 때는 미니배치의 평균·분산을 쓰고, 이동 평균으로 전체 평균·분산을 따로 쌓아 둔다. 추론 때는 그 이동 평균을 쓴다(PyTorch 의 `model.eval()`). 이 전환을 빼먹으면 배치 구성에 따라 같은 입력의 출력이 달라진다.
- **장점 3 의 한계**: 미니배치 통계의 잡음이 약한 규제 효과를 내는 것은 맞지만, Dropout 이나 weight decay 를 대신한다고 일반화할 수는 없다. 실제로 BN 을 쓰는 ResNet 계열도 weight decay 를 함께 쓴다.
- **왜 효과가 있는가**: 원 논문은 내부 공변량 이동(internal covariate shift) 감소로 설명했지만, 이후 연구(Santurkar et al., 2018)는 손실 곡면을 매끄럽게 해 큰 학습률을 가능하게 하는 효과가 더 중요하다고 본다.
