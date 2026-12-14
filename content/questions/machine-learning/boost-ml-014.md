---
id: boost-ml-014
topicId: machine-learning
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- rs
- ds
reviewTarget:
  noteId: boost-ml-index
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
  - '#81 재검수 fail 뒤 카드 전체 정정(fix/mle-codex-fail10)하고 재검수 pass'
  - 남은 P1·P2 4건(반복 2건)은 반영하지 않음
  at: '2026-12-14'
followUps:
- id: boost-ml-014-f1
  order: 1
  promptMd: 2차 볼록 함수 $f(x_1, x_2) = \frac{1}{2}(x_1^2 + 100x_2^2)$에서 초기점 $x^{(0)} = (10, 1)$로부터 최적화할 때, 조건수 $\kappa$를 구하고 경사하강법과 뉴턴법의 첫 스텝과 수렴 거동을 비교하세요. 나아가 일반 강볼록 함수에서의 수렴 차수 차이도 설명하세요.
  hintKo: 헤시안의 최대·최소 고윳값 비로 조건수를 구하고, 고정 학습률 경사하강법의 안정 조건 $\eta < 2/L$이 완만한 축의 이동에 어떤 제약을 주는지 확인하세요.
  rubricKeywords:
  - 조건수는 100이며 경사하강법 안정 학습률은 0.02 미만
  - 최적 고정 학습률 2/101에서도 수렴 계수 99/101로 지그재그 진동
  - 뉴턴법은 헤시안 역행렬로 축 스케일을 보정해 1스텝에 (0,0) 도달
  - 뉴턴법은 아핀 불변성을 가져 조건수에 둔감
  - 강볼록·Lipschitz 기울기에서 경사하강법은 선형 수렴, 뉴턴법은 비특이·Lipschitz 헤시안 조건에서 최적점 근방 이차 수렴
  modelAnswerKo: '주어진 함수의 헤시안은 $\nabla^2 f(x) = \operatorname{diag}(1, 100)$으로 최대 고윳값 $L=100$, 최소 고윳값 $\mu=1$이므로 조건수는 $\kappa = L/\mu = 100$입니다. 초기점 $x^{(0)} = (10, 1)$에서 기울기는 $\nabla f(x^{(0)}) = (10, 100)$입니다. 경사하강법은 가파른 $x_2$ 축에서 발산하지 않으려면 학습률이 $\eta < 2/L = 0.02$여야 하며, 이론적 최적 고정 학습률 $\eta^* = \frac{2}{L+\mu} = \frac{2}{101} \approx 0.0198$을 써도 첫 스텝이 $x^{(1)} = (\frac{990}{101}, -\frac{99}{101}) \approx (9.802, -0.980)$이 됩니다. 매 스텝 거리 축소 비율이 $\frac{\kappa-1}{\kappa+1} = \frac{99}{101} \approx 0.9802$에 불과해 $x_2$ 축으로 진동하면서 $x_1$ 축을 매우 느리게 이동합니다.


    반면 뉴턴법은 $x^{(1)} = x^{(0)} - (\nabla^2 f)^{-1}\nabla f(x^{(0)}) = (10, 1) - \operatorname{diag}(1, 0.01)(10, 100) = (0, 0)$으로 단 한 스텝 만에 전역 최솟값에 정확히 도달합니다. 헤시안 역행렬이 좌표축별 곡률 차이를 자동으로 보정하는 아핀 불변성을 갖고 있고, 2차 함수에서는 2차 테일러 근사가 정확하기 때문입니다. 기울기가 Lipschitz 연속인 강볼록 함수에서 적절한 스텝 크기의 경사하강법은 $O(\kappa \log(1/\epsilon))$ 스텝이 드는 선형 수렴을 보이는 반면, 뉴턴법은 최적점의 헤시안이 비특이이고 그 근방에서 헤시안이 Lipschitz 연속이면 최적점 근방에서 $\|x^{(k+1)} - x^*\| \le C \|x^{(k)} - x^*\|^2$의 국소 이차 수렴을 달성해, 조건수가 큰 문제에서 그 구간에 들어선 뒤에는 반복 횟수가 크게 줄어듭니다(국소 구간에 들어가기까지의 반복 수나 헤시안 선형계 풀이의 수치 안정성까지 보장하지는 않습니다).'
  maxScore: 10
- id: boost-ml-014-f2
  order: 2
  promptMd: 원 카드 해설은 2차 테일러 근사식 $f_{\text{approx}}$가 볼록하므로 기울기가 0인 점이 최솟값이라고 설명합니다. 비볼록(non-convex) 목적함수에서 이 전제가 언제 깨지며, 순수 뉴턴법이 안장점·극댓값 근방이나 최적점에서 먼 지점에서 겪는 실패 모드와 실전 보완책을 설명하세요.
  hintKo: 헤시안 행렬에 음수 고윳값이 섞여 있을 때 $-H^{-1}\nabla f$가 목적함수를 줄이는 하강 방향인지 따져 보세요.
  rubricKeywords:
  - 2차 근사는 헤시안이 양의 준정부호면 볼록, 양의 정부호면 엄밀히 볼록
  - 음수 고윳값이 있으면 뉴턴 방향이 하강 방향이 아닐 수 있고 안장점·극댓값으로 끌려갈 수 있음
  - 특이·불량 조건 헤시안에서 역행렬 계산 불안정과 스텝 폭발
  - 최적점에서 멀면 단위 스텝 순수 뉴턴법이 발산 가능
  - 라인서치·레벤버그-마쿼트 감쇠·신뢰영역법·가우스-뉴턴으로 보완
  modelAnswerKo: '2차 테일러 근사 $f_{\text{approx}}(y)$가 볼록 함수가 되려면 현재 점의 헤시안 $H = \nabla^2 f(x)$가 양의 준정부호(엄밀 최솟값은 양의 정부호 $H \succ 0$)여야 합니다. 신경망 같은 비볼록 손실 지형에서는 엄격한 안장점 근처에서 헤시안이 양수와 음수 고윳값을 동시에 갖는 부정치(indefinite) 행렬이 되고, 엄격한 국소 극댓값 근처에서는 음의 정부호가 됩니다($x^2-y^4$ 의 원점 같은 퇴화 안장점이나 $-x^2-y^4$ 의 원점 같은 퇴화 극댓값에서는 0 고윳값이 섞입니다). 이때 순수 뉴턴 스텝 $p = -H^{-1}\nabla f(x)$는 음의 곡률 방향 성분 때문에 $p^T \nabla f(x) < 0$인 하강 조건을 어길 수 있고(기울기 성분에 따라 하강 방향일 수도 있습니다), 2차 모델의 정상점인 안장점이나 극댓값 쪽으로 끌려갈 수 있습니다. 또한 $H$가 특이하거나 조건수가 극단적이면 스텝이 폭발하고, 볼록 함수라도 최적점에서 먼 지점에서는 단위 스텝 크기 때문에 발산할 수 있습니다.


    실전에서는 헤시안을 양의 정부호로 수정하거나 신뢰영역법을 써서 하강 방향을 확보한 뒤, Armijo 조건 등을 확인하는 백트래킹 라인서치를 결합한 감쇠 뉴턴법을 씁니다. 비볼록 문제에서는 목적함수와 방향 선택에 대한 조건 아래 기울기 노름이 0 으로 가거나 축적점이 정상점이라는 정도가 보장됩니다. 비볼록 구간에서는 대각항을 더해 $H + \lambda I \succ 0$가 되게 만드는 레벤버그-마쿼트(Levenberg-Marquardt) 감쇠나, 2차 근사가 유효한 반경 안에서만 해를 구하는 신뢰영역법(trust-region method)을 적용합니다. 비선형 최소제곱이나 확률 모델에서는 항상 양의 준정부호인 가우스-뉴턴 행렬이나 피셔 정보 행렬로 헤시안을 근사하고, 이 행렬도 특이할 수 있으므로 감쇠(레벤버그-마쿼트)를 더해 안정적인 하강 방향을 확보합니다.'
  maxScore: 10
- id: boost-ml-014-f3
  order: 3
  promptMd: 파라미터 수가 $d = 10^7$(천만 개)인 딥러닝 모델을 미니배치로 학습할 때, 표준 뉴턴법의 헤시안 저장 메모리(float32 기준)와 연산 복잡도를 계산해 왜 쓸 수 없는지 설명하세요. 그리고 L-BFGS, 헤시안-벡터 곱(HvP) 기반 방법, AdamW 같은 대안이 각각 어떤 트레이드오프를 갖는지 비교하세요.
  hintKo: $d \times d$ 행렬의 float32 바이트 수와 $O(d^3)$ 선형계 풀이 비용을 계산하고, 미니배치 노이즈가 준뉴턴 곡률 추정에 미치는 영향까지 비교하세요.
  rubricKeywords:
  - 헤시안 저장에 400TB 메모리와 스텝당 O(d^3) 연산 필요
  - L-BFGS는 O(md) 비용이지만 미니배치 기울기 노이즈에 취약
  - 헤시안-벡터 곱은 명시적 행렬 없이 미니배치 그래디언트 계산과 같은 차수의 비용으로 곡률 정보 계산
  - AdamW는 O(d) 상태(1차 모멘트·제곱 이동평균)로 좌표별 보폭을 조절해 미니배치 노이즈에 강하고 빠름(헤시안 대각 근사는 아님)
  - K-FAC·Shampoo 같은 블록 대각 근사는 상관 곡률과 비용의 절충
  modelAnswerKo: '파라미터가 $d = 10^7$개이면 전체 헤시안 행렬의 원소 수는 $d^2 = 10^{14}$개입니다. 원소당 $4$바이트(float32)만 써도 저장에 $4 \times 10^{14}$바이트, 즉 $400\text{ TB}$(약 $364\text{ TiB}$)가 필요해 대칭성을 이용해 절반만 저장해도 단일 GPU나 클러스터 메모리에 올릴 수 없습니다. 게다가 선형 방정식 $Hp = -g$를 직접 풀려면 $O(d^3) \approx 10^{21}$ 수준의 연산이 매 스텝 필요하므로 대규모 딥러닝에서는 표준 뉴턴법을 그대로 쓸 수 없습니다.


    이를 우회하는 L-BFGS는 최근 $m$개(보통 $5 \sim 20$)의 파라미터·기울기 차분 벡터만 저장해 $O(md)$ 메모리($m=10$이면 약 $800\text{ MB}$)와 시간으로 역헤시안을 근사하지만, 미니배치 노이즈가 섞이면 곡률 쌍이 오염돼 불안정해져 주로 풀배치 문제에 적합합니다. 헤시안-벡터 곱(HvP) 기반 트런케이티드 뉴턴법은 이중 역전파로 $H$를 구성하지 않고 미니배치 그래디언트 계산과 같은 차수의 비용으로 $Hv$를 구해 공액기울기법으로 풀지만(비볼록이면 음의 곡률을 감지해 멈추는 처리가 필요합니다), 스텝마다 내부 반복이 여러 번 돌아 벽시계 시간이 길어집니다. 실무 딥러닝의 표준인 AdamW는 $O(d)$ 상태($80\text{ MB}$)만으로 기울기의 1차 모멘트와 제곱 이동평균으로 파라미터별 보폭을 조절해(헤시안 대각을 근사하는 것은 아닙니다) 미니배치 노이즈에 강하고 빠르며, 파라미터 간 상관 곡률까지 일부 반영하고 싶을 때는 계층별 블록 대각 근사인 K-FAC이나 Shampoo를 메모리·연산 예산과 타협해 사용합니다.'
  maxScore: 10
---

## 문제

최적화 기법중 Newton’s Method와 Gradient Descent 방법에 대해 알고 있나요?

## 해설

> **Newton's Method**

함수 $f$의 2차 테일러 근사(quadratic approximation)은 다음과 같다.

$$
f(y)\approx f(x)+\nabla f(x)^T(y-x)+\frac{1}{2}(y-x)^T\nabla^2f(x)(y-x),
\\
f_{\text{approx}}(y)=f(x)+\nabla f(x)^T(y-x)+\frac{1}{2}(y-x)^T\nabla^2f(x)(y-x)
$$

여기서 $y$는 다음 스텝의 $x$ 값인 $x^+$이다. 또한 quadratic approximation을 $f_{\text{approx}}$로 정한다.

이 $f_{\text{approx}}$ 즉, quadratic approximation을 최소로 만드는 입력 $y$를 찾으려 한다. 이때 $f_{\text{approx}}$는 convex이므로 위 식의 gradient를 0으로 만드는 입력 $y$가 $f_{\text{approx}}$를 최소로 만들 것이다. 이 결과가 Newton’s method에서의 step update 식이 된다. 아래 식의 미분은 $y$에 대한 미분 임을 기억하자.

$$
\nabla f_{\text{approx}}(y)=\nabla f(x)+\frac{1}{2}\left((\nabla^2f(x))^T(y-x)+(y-x)^T\nabla^2f(x)\right)
\\
=\nabla f(x)+\nabla^2f(x)(y-x)\qquad\qquad\qquad
\\
= 0,\qquad\qquad\qquad\qquad\qquad\qquad\qquad\quad\;\,
\\
\Leftrightarrow y=x-(\nabla^2f(x))^{-1}\nabla f(x)\qquad\qquad\;
$$

> **Gradient Descent**

Gradient descent에서는 함수 $f$의 2차 테일러 근사항을 사용하고, 2차 항의 경우 실제 2차 미분 결과가 아닌, 정방행렬(identity matrix)과 이를 $t$로 나눈 값으로 가정한다.

$$
f(y)\approx f(x)+\nabla f(x)^T(y-x)+\frac{1}{2t}\parallel y-x\parallel^2_2,
\\
f_{\text{approx}}(y)=f(x)+\nabla f(x)^T(y-x)+\frac{1}{2t}\parallel y-x\parallel^2_2
$$

Newton’s method와 동일하게 위 근사식의 gradient가 0인 $y$ 값, 즉 $x^+$를 정할 수 있다.

$$
\nabla f(y)=\nabla f(x)+\frac{1}{t}(y-x),
\\
=0,\qquad\qquad\;
\\
\Leftrightarrow y=x-t\nabla f(x)
$$

> **Newton's method**와 **Gradient descent**의 step에 따른 수렴 방향 비교

<img src="https://convex-optimization-for-all.github.io/img/chapter_img/chapter14/gd.jpeg">

- 파랑: Newton's method
- 검정: Gradient descent

Gradient descent는 2차 미분항을 정방행렬에 상수가 곱해진 값으로 가정하고 gradient를 계산하기 때문에, 등고선(contour)의 접선 방향에 수직하게(perpendicular) 수렴함을 확인할 수 있고, Newton’s method에 비해 느린 수렴 속도를 보인다.

**References**
- [14-01-01 Newton's method interpretation - 모두를 위한 컨벡스 최적화](https://convex-optimization-for-all.github.io/contents/chapter14/2021/03/26/14_01_01_newton_method_interpretation/)
- [뉴턴법/뉴턴-랩슨법의 이해와 활용(Newton's method) - 다크 프로그래머](https://darkpgmr.tistory.com/58)
- [Gradient Descent 탐색 방법 - 다크 프로그래머](https://darkpgmr.tistory.com/133)
- [4주차\_#2. 최적화 기법중 Newton's Method와 Gradient Descent 방법을 설명하세요. - 내가 보려고 만든 공간](https://astralworld58.tistory.com/86)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **원문 수식 바로잡기**: 경사하강법 유도에서 좌변은 원함수가 아니라 2차 대리함수의 기울기 $\nabla f_{\mathrm{approx}}(y) = \nabla f(x) + \frac{1}{t}(y - x)$ 다. 뉴턴 유도도 열벡터로 쓰면 2차항의 미분이 $H(y - x)$ 다.
