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
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-07'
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
