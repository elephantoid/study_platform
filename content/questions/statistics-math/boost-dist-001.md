---
id: boost-dist-001
topicId: statistics-math
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- rs
- ds
reviewTarget:
  noteId: boost-dist-index
status: draft
generation:
  by: claude-code
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-02'
---

## 문제

베르누이 분포는 무엇이고, 확률질량함수와 기댓값·분산은 어떻게 되나요?

## 해설

우선 베르누이 시행이란 결과가 두 가지 중 하나만 나오는 것을 말한다. 베르누이 확률변수는 시행결과가 $0$ 또는 $1$이 나오므로 이산확률변수이다.

- `pmf` : $\operatorname{Bern}(x;\theta) = \theta^x(1-\theta)^{1-x}$
- `expectation` : $E[X] = \theta$
- `variance` : $\operatorname{Var}[X] = \theta ( 1-\theta)$

**References**
- [확률분포 : 베르누이분포, 이항분포, 카테고리분포, 다항분포 - Fall in Machine-Learning](https://imjuno.tistory.com/entry/basicdistribution)
- [8.2 베르누이분포와 이항분포 - 데이터 사이언스 스쿨](https://datascienceschool.net/02%20mathematics/08.02%20%EB%B2%A0%EB%A5%B4%EB%88%84%EC%9D%B4%EB%B6%84%ED%8F%AC%EC%99%80%20%EC%9D%B4%ED%95%AD%EB%B6%84%ED%8F%AC.html)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- 베르누이 분포는 시행 횟수가 1인 이항 분포다($\operatorname{Bin}(1, \theta)$).
- 분산 $\theta(1 - \theta)$는 $\theta = 1/2$에서 가장 크고(1/4), $\theta$가 0이나 1에 가까울수록 0에 가까워진다.
- 관측값 $x_1, \dots, x_n$으로 $\theta$를 최대우도 추정하면 표본 평균(성공 비율)이다. 이진 분류의 이진 교차 엔트로피 손실은 베르누이 분포의 음의 로그우도와 같다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「베르누이 분포」_
