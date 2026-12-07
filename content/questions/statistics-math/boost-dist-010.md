---
id: boost-dist-010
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
followUps:
- id: boost-dist-010-f1
  order: 1
  promptMd: 동전의 앞면 확률 $\theta$에 대한 사전분포를 $\operatorname{Beta}(2, 2)$로 두고, 10번 던져 앞면이 7번 나왔습니다. 사후분포와 사후 평균, MAP 추정값을 구하세요. 계산이 이렇게 간단한 이유는 무엇인가요?
  hintKo: 이항 우도 θ⁷(1−θ)³에 사전분포의 밀도를 곱해 보세요.
  rubricKeywords:
  - 사후분포 Beta(2+7, 2+3) = Beta(9, 5)
  - 사후 평균 9/14 ≈ 0.643
  - MAP (α-1)/(α+β-2) = 8/12 ≈ 0.667, 최대우도 0.7
  - 우도와 사전분포가 같은 꼴이라 곱도 베타(켤레 사전분포)
  modelAnswerKo: '우도는 $\theta^7(1 - \theta)^3$에 비례하고 사전분포 밀도는 $\theta^{1}(1 - \theta)^{1}$에 비례하므로, 곱한 사후분포는 $\theta^{8}(1 - \theta)^{4}$에 비례합니다. 이는 $\operatorname{Beta}(9, 5)$입니다. 사후 평균은 $9/14 \approx 0.643$이고, MAP 추정값은 최빈값 $(\alpha - 1)/(\alpha + \beta - 2) = 8/12 \approx 0.667$입니다. 최대우도 추정값 0.7보다 사전분포의 중심 0.5 쪽으로 당겨졌습니다.


    이항 우도와 베타 분포가 모두 $\theta^a(1 - \theta)^b$ 꼴이라 곱해도 같은 꼴이 되기 때문입니다. 이런 사전분포를 켤레 사전분포라 하고, 적분 없이 모수에 관측 횟수만 더하면 됩니다.'
  maxScore: 10
- id: boost-dist-010-f2
  order: 2
  promptMd: 베타 분포의 모수 $\alpha$, $\beta$를 바꾸면 모양이 어떻게 달라지나요? $\operatorname{Beta}(1, 1)$, $\operatorname{Beta}(0.5, 0.5)$, $\operatorname{Beta}(10, 10)$, $\operatorname{Beta}(2, 8)$을 비교하세요.
  hintKo: 평균 α/(α+β)와, α+β가 커질 때 분산이 어떻게 되는지 보세요.
  rubricKeywords:
  - Beta(1,1)은 균등분포
  - Beta(0.5,0.5)는 양 끝이 높은 U자 모양
  - Beta(10,10)은 0.5 근처에 몰린 종 모양
  - Beta(2,8)은 평균 0.2로 0 쪽에 몰리고 오른쪽 꼬리가 긴 모양
  - α+β가 클수록 분산이 작아 확신이 큼
  modelAnswerKo: '평균은 $\alpha/(\alpha + \beta)$이고, $\alpha + \beta$가 클수록 분산이 작아져 한곳에 몰립니다. $\operatorname{Beta}(1, 1)$은 $[0, 1]$의 균등분포로 아무 정보가 없는 사전분포입니다. $\operatorname{Beta}(0.5, 0.5)$는 두 모수가 1보다 작아 0과 1 근처가 높은 U자 모양입니다(베르누이 모수의 제프리스 사전분포).


    $\operatorname{Beta}(10, 10)$은 평균 0.5에 몰린 종 모양으로, 갱신식 $\operatorname{Beta}(\alpha + s, \beta + f)$에서 더해지는 횟수로 치면 앞면과 뒷면을 각각 약 10번씩 본 만큼의 무게를 가진 강한 믿음입니다. $\operatorname{Beta}(2, 8)$은 평균 0.2로 0 쪽에 몰리고 오른쪽으로 꼬리가 긴 모양입니다. 그래서 $\alpha + \beta$를 사전분포의 무게(가상 관측 수)로, $\alpha/(\alpha + \beta)$를 사전에 믿는 확률로 보고 정합니다.'
  maxScore: 10
- id: boost-dist-010-f3
  order: 3
  promptMd: 광고 A는 2번 노출에 2번 클릭, 광고 B는 1000번 노출에 300번 클릭했습니다. 클릭률 그대로 순위를 매기면 어떤 문제가 있고, 베타 분포로 어떻게 보완할 수 있나요?
  hintKo: 노출 수가 적은 광고의 추정값은 얼마나 믿을 수 있을까요? 전체 광고의 평균 클릭률을 사전분포로 써 보세요.
  rubricKeywords:
  - A의 100%는 노출 2번이라 불확실성이 매우 큼
  - 전체 클릭률로 정한 베타 사전분포로 수축(shrinkage)
  - 사후 평균 (α + 클릭) / (α + β + 노출)
  - 사후분포의 하위 분위수로 보수적 순위, 또는 톰슨 샘플링으로 탐색
  modelAnswerKo: '클릭률 그대로면 A가 100%로 1등이지만, 노출 2번으로는 실제 클릭률이 어느 정도인지 거의 알 수 없습니다. 노출이 적은 광고일수록 극단적인 값이 나오기 쉬워 순위가 운에 좌우됩니다.


    전체 광고의 클릭률 분포에 맞춘 베타 사전분포를 두고 사후 평균 $(\alpha + \text{클릭})/(\alpha + \beta + \text{노출})$을 씁니다. 예를 들어 평균 0.3, 무게 10인 $\operatorname{Beta}(3, 7)$을 쓰면 A는 $5/12 \approx 0.42$, B는 $303/1010 = 0.30$입니다. A의 추정값은 사전분포 쪽으로 크게 당겨지고 B는 거의 그대로입니다. 평균으로는 여전히 A가 앞서지만 A의 불확실성은 훨씬 큽니다. 사후분포의 5% 분위수로 보면 A의 $\operatorname{Beta}(5, 7)$은 약 0.20, B의 $\operatorname{Beta}(303, 707)$은 약 0.28이라 B가 앞섭니다. 이렇게 하위 분위수로 순위를 매겨 보수적으로 고르거나, 사후분포에서 표본을 뽑아 고르는 톰슨 샘플링으로 노출을 나눠 탐색과 활용을 함께 할 수 있습니다.'
  maxScore: 10
---

## 문제

베타 분포는 어떤 값의 분포이고 왜 베이지안 추정에 쓰이나요? 확률밀도함수를 설명하세요.

## 해설

베타 분포는 두 모수 $\alpha$, $\beta$를 가지며 0과 1 사이의 값을 갖는 연속확률분포로, 밀도의 정규화 상수에 **베타 함수**가 쓰인다.

베타 함수는 $B(\alpha, \beta) = \frac{\Gamma(\alpha)\Gamma(\beta)}{\Gamma(\alpha + \beta)}$이다. 정수에서는 $B(a, b) = \frac{(a-1)!\,(b-1)!}{(a+b-1)!}$로 이항 계수의 역수와 비슷한 꼴이라, 팩토리얼을 일반화한 감마 함수로 나타낼 수 있다.

베타 분포의 값은 $0 \sim 1$사이이며 감마 분포와 마찬가지로 베이지안 추정을 위해 사용된다.

$$
\operatorname{Beta}(x; \alpha, \beta) = \frac{\Gamma(\alpha + \beta )}{\Gamma ( \alpha ) \Gamma ( \beta )} x^{\alpha - 1} (1 - x)^{\beta - 1}
$$

![](https://raw.githubusercontent.com/boost-devs/ai-tech-interview/HEAD/answers/img/1-statistics-math/beta-distribution.png)

**References**
- [갈아먹는 통계 기초 [1] 확률 분포 정리 - 갈아먹는 머신러닝](https://yeomko.tistory.com/33)
- [8.7 베타분포, 감마분포, 디리클레분포 - datascience school](https://datascienceschool.net/02%20mathematics/08.07%20%EB%B2%A0%ED%83%80%EB%B6%84%ED%8F%AC,%20%EA%B0%90%EB%A7%88%EB%B6%84%ED%8F%AC,%20%EB%94%94%EB%A6%AC%ED%81%B4%EB%A0%88%20%EB%B6%84%ED%8F%AC.html)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **기댓값과 분산**: $E[X] = \frac{\alpha}{\alpha + \beta}$, $\operatorname{Var}[X] = \frac{\alpha\beta}{(\alpha + \beta)^2(\alpha + \beta + 1)}$이다. $\operatorname{Beta}(1, 1)$은 $[0, 1]$의 균등분포다.
- **켤레 사전분포**: 0과 1 사이의 값이라 베르누이·이항 분포의 성공 확률 $\theta$에 대한 사전분포로 쓴다. 사전분포가 $\operatorname{Beta}(\alpha, \beta)$이고 성공 $s$번, 실패 $f$번을 관측하면 사후분포는 $\operatorname{Beta}(\alpha + s, \beta + f)$로 같은 꼴이다. 그래서 $\alpha$, $\beta$를 미리 본 가상의 성공·실패 횟수처럼 해석할 수 있다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「베타 분포」_
