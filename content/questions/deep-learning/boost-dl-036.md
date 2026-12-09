---
id: boost-dl-036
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
  model: rule-based/extract_interview@1
  at: '2026-12-07'
hidden:
  reason: 줄 수를 묻는 잡담(「MNIST MLP 를 numpy 로 만들면 몇 줄?」). 판단 기준이 없다. numpy 구현은 io-mlc-c01~c05 가 다룬다.
  decidedBy: human
  date: '2026-12-07'
---

## 문제

간단한 MNIST 분류기를 MLP+CPU 버전으로 numpy로 만든다면 몇줄일까?

## 해설

2-layer 신경망을 구현한다고 했을 때, 100줄 이내로 만들 수 있다.

**References**
- [deeplearning_from_scratch - youbeebee](https://github.com/youbeebee/deeplearning_from_scratch/blob/master/ch4.%EC%8B%A0%EA%B2%BD%EB%A7%9D%20%ED%95%99%EC%8A%B5/4.5.%ED%95%99%EC%8A%B5%20%EC%95%8C%EA%B3%A0%EB%A6%AC%EC%A6%98%20%EA%B5%AC%ED%98%84%ED%95%98%EA%B8%B0.py)
- [4장.신경망 학습 - 밑바닥부터 시작하는 딥러닝(도서)](http://m.yes24.com/Goods/Detail/34970929)
