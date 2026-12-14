---
id: boost-dl-020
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
  model: rule-based/extract_interview@1 + claude-sonnet-5-5
  at: '2026-12-10'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - '재검수: 이전 지적(P0 역전파 대상) 해결 확인'
  at: '2026-12-15'
followUps:
- id: boost-dl-020-f1
  order: 1
  promptMd: 수치 미분, forward-mode 자동 미분, reverse-mode 자동 미분의 비용을 비교하고, 딥러닝이 역전파를 쓰는 이유와 대가를 설명하세요.
  hintKo: 스칼라 손실과 P개 파라미터 사이의 야코비안 모양을 보세요.
  rubricKeywords:
  - 야코비안은 1×P
  - 수치 미분·forward-mode는 파라미터 방향마다 계산
  - reverse-mode는 한 번의 VJP로 모든 기울기
  - 순전파의 상수배 계산
  - 중간 활성화 저장 메모리
  modelAnswerKo: '스칼라 손실이 $P$개 파라미터에 의존하면 야코비안은 $1\times P$입니다. 수치 미분은 좌표마다 순전파가 필요하고 반올림·절단 오차도 있습니다. forward-mode는 입력 방향 하나의 JVP를 한 번에 구하므로 모든 열에는 $P$번이 필요합니다. reverse-mode는 출력에서 시작한 VJP 한 번으로 행 전체, 즉 모든 파라미터 기울기를 순전파의 상수배 비용에 구합니다.


    파라미터가 많고 손실이 하나인 딥러닝에 reverse-mode가 맞는 이유입니다. 대가는 각 국소 미분에 필요한 순전파 중간 활성화를 저장해야 해 메모리가 배치 크기와 층 수에 따라 커진다는 점입니다.'
  maxScore: 10
- id: boost-dl-020-f2
  order: 2
  promptMd: 직접 구현한 역전파를 gradient check로 검증하는 절차와 판정 기준, 오탐을 막기 위한 주의점을 설명하세요.
  hintKo: 중심차분, 상대오차, 미분 불가능한 점과 확률 계층을 다루세요.
  rubricKeywords:
  - 중심차분 (L(θ+ε)−L(θ−ε))/(2ε)
  - double 정밀도와 적절한 ε
  - 절대·상대 허용오차를 함께 사용
  - ReLU·max의 꺾임점 회피
  - dropout 시드 고정과 작은 입력
  modelAnswerKo: '파라미터 좌표를 $\pm\epsilon$만큼 바꿔 중심차분 $[L(\theta+\epsilon e_i)-L(\theta-\epsilon e_i)]/(2\epsilon)$을 구하고 역전파 값과 비교합니다. 작은 모델과 입력에서 double 정밀도, 보통 $\epsilon\approx10^{-5}$를 씁니다. 기울기가 0 근처면 상대오차가 불안정하므로 $|a-n|\leq\mathrm{atol}+\mathrm{rtol}\max(|a|,|n|)$처럼 절대·상대 허용오차를 함께 둡니다.


    ReLU나 max의 꺾임점 근처에서는 미분이 하나로 정해지지 않으므로 해당 좌표를 피합니다. dropout과 데이터 증강은 시드를 고정하거나 끄고, 배치 정규화의 모드도 고정합니다. 모든 좌표는 비싸므로 무작위 일부를 검사하되 여러 모양과 경계 사례를 포함합니다.'
  maxScore: 10
- id: boost-dl-020-f3
  order: 3
  promptMd: 활성화 메모리 때문에 OOM이 날 때 activation checkpointing은 무엇을 저장하고 무엇을 다시 계산하며, 어떤 비용과 정확성 주의점이 있나요?
  hintKo: 층을 여러 구간으로 나누고 경계 출력만 저장한다고 생각하세요.
  rubricKeywords:
  - 역전파에 중간 활성화 필요
  - 구간 경계만 저장
  - 역전파 때 해당 구간 순전파 재계산
  - 메모리 절감과 계산 증가의 교환
  - dropout RNG와 BN 통계의 재계산 주의
  modelAnswerKo: '역전파는 각 층의 입력이나 출력이 필요해 순전파 활성화를 저장합니다. checkpointing은 일부 구간 경계의 출력만 남기고 내부 활성화를 버린 뒤, 역전파가 그 구간에 도달하면 경계부터 순전파를 다시 실행해 필요한 값을 복원합니다. 메모리를 크게 줄이는 대신 추가 순전파만큼 학습 시간이 늘어나는 시간-메모리 교환입니다.


    재계산 결과가 원래와 같아야 합니다. dropout은 같은 마스크를 쓰도록 RNG 상태를 보존해야 하고, 배치 정규화 running 통계가 재계산에서 두 번 갱신되지 않게 해야 합니다. 혼합 정밀도, 작은 micro-batch와 gradient accumulation도 함께 비교합니다.'
  maxScore: 10
---

## 문제

Back Propagation에 대해서 쉽게 설명 한다면?

## 해설

역전파 알고리즘은 Loss에 대한 입력값의 기울기(미분값)를 출력층 layer에서부터 계산하여 거꾸로 전파시키는 것이다.

이렇게 거꾸로 전파시켜서 최종적으로 출력층에서의 output값에 대한 입력층에서의 input data의 기울기 값을 구할 수 있다.

이 과정에서 **chain rule**이 이용된다.

출력층 바로 전 layer에서부터 기울기(미분값)을 계산하고 이를 점점 거꾸로 전파시키면서 전 layer들에서의 기울기와 서로 곱하는 형식으로 나아가면 최종적으로 출력층의 output에 대한 입력층에서의 input의 기울기(미분값)을 구할 수가 있다. 이를 그림으로 나타내면 아래와 같다.

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/3-deep-learning/backpropagation.png)

역전파 알고리즘이 해결한 문제가 바로 파라미터가 매우 많고 layer가 여러개 있을때 가중치w와 b를 학습시키기 어려웠다는 문제이다.

이는 역전파 알고리즘으로 각 layer에서 기울기 값을 구하고 그 기울기 값을 이용하여 Gradient descent 방법으로 가중치w와 b를 update시키면서 해결되었다.

**References**
- [딥러닝 역전파 backpropagation이란? - 프라이데이](https://ganghee-lee.tistory.com/31)
- [3.14. 순전파(forward propagation), 역전파(back propagation), 연산 그래프 - Dive into Deep Learning](https://ko.d2l.ai/chapter_deep-learning-basics/backprop.html)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 바로잡기**: 원문은 역전파로 "출력층 output 에 대한 입력층 input data 의 기울기" 를 구한다고 하지만, 학습에서 역전파가 미분하는 것은 모델 출력이 아니라 스칼라 손실 $L$ 이고, 최종 목표는 각 층의 가중치·편향에 대한 기울기 $\partial L / \partial W^{(l)}, \partial L / \partial b^{(l)}$ 다. 중간 활성화의 기울기는 이를 구하려고 거꾸로 전달하는 값이며, 입력 데이터에 대한 기울기 $\partial L / \partial x$ 는 saliency map·적대적 예제 같은 특수 목적에서만 구한다.
