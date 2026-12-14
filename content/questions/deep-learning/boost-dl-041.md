---
id: boost-dl-041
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
  model: rule-based/extract_interview@1 + claude-opus-5-5 + claude-sonnet-5-5
  at: '2026-12-10'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  at: '2026-12-14'
followUps:
- id: boost-dl-041-f1
  order: 1
  promptMd: $5\times5$ 합성곱 한 층 대신 $3\times3$ 합성곱 두 층을 쌓는 이유를 수용영역, 파라미터 수, 표현력 관점에서 설명하세요.
  hintKo: 입출력 채널 수가 모두 C일 때 두 구성의 가중치 수를 비교하세요.
  rubricKeywords:
  - 3×3 두 층의 수용영역은 5×5
  - bias 제외 가중치 18C² 대 25C²
  - 비선형 활성화가 하나 더 들어가 표현력 증가
  - stride·pooling·dilation으로 수용영역 확대
  - 유효 수용영역은 이론값보다 작을 수 있음
  modelAnswerKo: 'stride 1인 $3\times3$ 합성곱 두 층을 쌓으면 출력 한 점이 보는 입력은 $5\times5$가 됩니다. 채널 수가 모두 $C$라면 bias를 제외한 가중치는 $2\cdot9C^2=18C^2$로 $25C^2$보다 적고, 층 사이에 비선형 함수가 하나 더 들어가 표현력도 커집니다.


    $3\times3$ 층을 $L$개 쌓으면 이론적 수용영역은 $2L+1$로 커집니다. 전체 문맥이 필요하면 stride나 pooling으로 해상도를 줄이거나 dilated convolution으로 간격을 넓힙니다. 다만 실제 기여도는 중앙에 몰려 유효 수용영역이 이론값보다 작을 수 있으므로 구조 선택과 함께 검증해야 합니다.'
  maxScore: 10
- id: boost-dl-041-f2
  order: 2
  promptMd: 합성곱은 이동 등변성을 갖는데도 입력을 한 픽셀 옮겼을 때 예측이 크게 바뀌는 이유는 무엇이며, 어떻게 완화하겠습니까?
  hintKo: stride 2나 stride가 2인 pooling이 격자의 어느 위치를 남기는지 생각해 보세요.
  rubricKeywords:
  - stride·다운샘플링 pooling의 위상 변화
  - 저역통과 없는 샘플링의 aliasing
  - zero padding이 경계 위치 단서 제공
  - blur 후 다운샘플링과 이동 증강
  - 이동 일관성 평가
  modelAnswerKo: 'stride 1 합성곱 자체는 입력이 이동하면 특징 맵도 이동합니다. 하지만 stride 2 합성곱이나 stride가 2인 pooling은 격자의 일부만 남기므로 한 픽셀 이동만으로 샘플링 위상이 달라지고, 저역통과 없이 줄이면 aliasing이 생겨 특징 값 자체가 변합니다. zero padding도 경계에서만 0을 보여 주어 모델이 절대 위치를 추론하게 할 수 있습니다.


    다운샘플링 전에 blur 같은 저역통과 필터를 적용하고, 이동·크롭 증강과 적절한 padding을 씁니다. 입력을 여러 방향으로 옮겼을 때 예측 분포가 얼마나 일관적인지 별도 테스트로 측정해야 합니다. pooling을 썼다는 이유만으로 이동 불변성이 자동 보장되지는 않습니다.'
  maxScore: 10
- id: boost-dl-041-f3
  order: 3
  promptMd: 라벨 5천 장으로 처음부터 학습할 때와 수억 장으로 사전학습할 수 있을 때 CNN과 비전 트랜스포머 중 무엇을 고르겠습니까? 입력 해상도를 가로세로 두 배로 키우면 연산량은 어떻게 달라지나요?
  hintKo: 데이터 효율을 주는 귀납 편향과 전역 어텐션의 토큰 수 복잡도를 함께 보세요.
  rubricKeywords:
  - 소량 데이터·사전학습 없음이면 CNN의 지역성과 가중치 공유가 유리
  - 대규모 사전학습이면 ViT도 경쟁력
  - 구성을 고정한 합성곱은 픽셀 수에 선형이라 약 4배
  - 고정 패치의 전역 self-attention 쌍 연산은 약 16배
  - 윈도우 어텐션·큰 패치·합성곱 stem
  modelAnswerKo: '5천 장으로 처음부터 학습한다면 지역성과 가중치 공유가 구조에 들어 있는 CNN이 보통 데이터 효율이 좋습니다. 대규모 사전학습이 가능하면 ViT도 그 규칙을 데이터에서 배울 수 있어 대등하거나 우수할 수 있고, 실제로는 이용 가능한 사전학습 가중치가 선택을 크게 좌우합니다.


    패치 크기와 모델 구성을 고정한 채 해상도를 두 배로 키우면 픽셀과 패치 토큰 수가 네 배가 됩니다. 합성곱 비용은 픽셀 수에 대체로 선형이라 약 네 배지만, 전역 self-attention의 토큰 쌍 연산은 $N$에 대해 $O(N^2)$이므로 그 부분은 약 16배가 됩니다. 고해상도에서는 지역 윈도우, 더 큰 패치, 합성곱 stem 같은 방법으로 줄입니다.'
  maxScore: 10
---

## 문제

이미지 분류(예: MNIST)에 CNN 대신 MLP 를 써도 잘 될까요? 두 구조의 차이를 귀납 편향(inductive bias) 관점에서 설명하세요.

## 해설

Convolution 레이어는 receptive field 를 통해 이미지의 위치 정보까지 고려할 수 있다는 장점이 있다.

반면 MLP 는 모두 Fully connected 구조라서 이웃한 픽셀이 서로 관련 있다는 지역성과, 같은 패턴은 위치가 달라도 같은 특징이라는 사실을 구조에 담지 못한다. 픽셀마다 다른 가중치를 쓰므로 위치 정보 자체는 있지만, 위치가 조금만 바뀐 같은 숫자도 따로 배워야 한다.

따라서 MNIST 분류기에서 MLP 를 사용하면 CNN 을 사용했을 때보다 대체로 성능이 낮다.

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **MNIST 에서는 MLP 도 꽤 잘 된다**: 은닉층 몇 개짜리 MLP 도 테스트 정확도 98% 안팎이 나온다. CNN 은 99% 이상이다. 숫자가 가운데 정렬된 작은 흑백 이미지라 MLP 의 약점이 덜 드러난다.
- **CNN 의 귀납 편향**: 작은 필터로 이웃 픽셀만 보는 지역성, 같은 필터를 모든 위치에 쓰는 가중치 공유(파라미터가 크게 줄어든다), 그 결과 입력이 이동하면 특징 맵도 같이 이동하는 이동 등변성이다. 풀링을 더하면 작은 이동에 덜 민감해진다.
- **이미지가 커지면 차이가 커진다**: 224×224×3 입력을 은닉 1,000개 층에 완전 연결하면 그 층만 가중치가 약 1.5억 개다. 같은 크기의 합성곱 층은 필터 크기와 채널 수에만 비례한다.
- **반론**: 귀납 편향이 약한 구조도 데이터가 아주 많으면 따라잡는다. 비전 트랜스포머와 MLP-Mixer 는 패치 단위로 나눈 뒤 큰 데이터로 학습해 CNN 과 비슷하거나 나은 성능을 냈다. 데이터가 적을수록 CNN 의 귀납 편향이 유리하다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「CNN이 아닌 MLP로 해도 잘 될까?」_
