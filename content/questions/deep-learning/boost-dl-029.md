---
id: boost-dl-029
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
  - '재검수: 이전 지적(P0 드롭아웃 추론 스케일, P1 MC dropout 불확실성 구분) 해결 확인'
  at: '2026-12-15'
followUps:
- id: boost-dl-029-f1
  order: 1
  promptMd: 드롭아웃 확률이 p 일 때, 학습과 추론에서 출력의 크기를 어떻게 맞추나요? inverted dropout 은 무엇인가요?
  hintKo: 학습 때 뉴런 출력의 기댓값과 추론 때 출력을 비교해 보세요.
  rubricKeywords:
  - 학습 때 남은 뉴런 출력 기댓값이 (1-p) 배로 줄어듦
  - '원 방식: 추론 때 가중치를 (1-p) 배'
  - 'inverted dropout: 학습 때 남은 출력을 1/(1-p) 배'
  - 추론은 그대로라 코드가 단순
  - 추론 시 드롭아웃을 끄는 eval 모드
  modelAnswerKo: '확률 p 로 출력을 0 으로 만들면 학습 때 각 뉴런 출력의 기댓값이 원래의 (1−p) 배가 됩니다. 추론 때는 모든 뉴런을 쓰므로 그대로 두면 다음 층이 받는 값의 크기가 학습 때와 달라집니다. 원래 논문 방식은 추론 때 가중치에 (1−p) 를 곱해 맞췄습니다.


    지금 프레임워크가 쓰는 inverted dropout 은 반대로 학습 때 남은 출력에 1/(1−p) 를 곱해 기댓값을 원래대로 유지합니다. 그러면 추론 때는 아무것도 하지 않아도 되어 코드가 단순합니다. 대신 추론 시에는 반드시 eval 모드로 드롭아웃을 꺼야 합니다.'
  maxScore: 10
- id: boost-dl-029-f2
  order: 2
  promptMd: 배치 정규화와 드롭아웃을 함께 쓰면 성능이 떨어지는 경우가 있습니다. 왜 그런가요?
  hintKo: 드롭아웃이 학습과 추론에서 다음 층 입력의 분산을 어떻게 바꾸는지 생각해 보세요.
  rubricKeywords:
  - 드롭아웃이 학습 때 활성값 분산을 바꿈
  - BN 은 학습 때 그 분산으로 이동 통계를 쌓음
  - 추론 때 드롭아웃이 꺼지면 분산이 달라져 통계 불일치(variance shift)
  - 드롭아웃을 BN 뒤·마지막 층 근처에만 두기
  - BN 이 있으면 드롭아웃을 줄이거나 빼기
  modelAnswerKo: 드롭아웃은 학습 때 활성값 일부를 0 으로 만들고 나머지를 키우므로, 기댓값은 맞춰도 분산은 추론 때와 다릅니다. 드롭아웃 뒤에 배치 정규화가 있으면 BN 은 학습 중에 이 분산으로 이동 통계를 쌓는데, 추론 때 드롭아웃이 꺼지면 실제 입력 분산이 그 통계와 맞지 않습니다. 이런 분산 이동이 층을 지나며 쌓여 성능이 떨어집니다. 그래서 드롭아웃은 모든 BN 층 뒤, 마지막 분류층 근처에만 두거나, BN 을 쓰는 합성곱 신경망에서는 드롭아웃을 줄이거나 빼는 경우가 많습니다.
  maxScore: 10
- id: boost-dl-029-f3
  order: 3
  promptMd: 추론 시에도 드롭아웃을 켜 둔 채 여러 번 예측하는 방법(MC dropout)은 무엇에 쓰나요? 한계는 무엇인가요?
  hintKo: 같은 입력에 대한 예측이 매번 달라진다면 그 흩어짐이 무엇을 나타낼 수 있는지 생각해 보세요.
  rubricKeywords:
  - 드롭아웃을 켠 채 T 번 예측해 평균과 분산
  - 분산을 모델 불확실성(인식적 불확실성) 추정으로 사용
  - 베이지안 근사로 해석
  - 추론 비용 T 배
  - 보정이 완벽하지 않아 딥 앙상블보다 약한 경우가 많음
  modelAnswerKo: 추론 때 드롭아웃을 켠 채 같은 입력을 T 번 예측하면 매번 다른 하위 네트워크가 예측하므로 결과가 흩어집니다. 평균을 최종 예측으로 쓰고, T 번 예측끼리 흩어진 정도(예측 분산이나 상호정보량)를 모델이 그 입력을 얼마나 모르는지(인식적 불확실성)의 추정으로 씁니다. 평균 예측의 엔트로피는 데이터 자체의 모호성까지 합친 전체 불확실성이라 따로 구분합니다. 드롭아웃 학습을 베이지안 신경망의 근사로 해석한 데서 나온 방법이라, 학습 분포 밖의 입력이나 사람 검토가 필요한 예측을 골라내는 데 씁니다. 한계는 추론 비용이 T 배라는 점과, 불확실성이 실제 오류 확률과 잘 맞지 않아 여러 모델을 따로 학습한 딥 앙상블보다 품질이 떨어지는 경우가 많다는 점입니다.
  maxScore: 10
---

## 문제

Dropout의 효과는?

## 해설

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/dropout-nn.png)

드롭아웃(Dropout)은 <strong>설정된 확률 $p$만큼 은닉층(hidden layer)에 있는 뉴런을 무작위로 제거하는 방법</strong>으로, 오버피팅을 방지하기 위한 방법 중 하나이다. (정확히는 출력을 0으로 만들어 더이상의 전파가 되지 않도록 한다.) 드롭아웃(Dropout)은 학습 때마다 무작위로 뉴런을 제거하므로 매번 다른 모델을 학습시키는 것으로 해석할 수 있다. 그리고 추론 시 출력에 유지 확률 $1-p$를 곱함으로써 앙상블 학습에서 여러 모델의 평균을 내는 효과를 얻을 수 있다.

**References**
- [3.13. 드롭아웃(dropout) - Dive into Deep Learning](https://ko.d2l.ai/chapter_deep-learning-basics/dropout.html)
- [An Intuitive Explanation to Dropout - towards data science](https://towardsdatascience.com/an-intuitive-explanation-to-dropout-749c7fb5395c)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._
