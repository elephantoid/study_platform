---
id: boost-dist-007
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

카이제곱 분포는 어떻게 만들어지는 분포인가요? 자유도의 의미와 함께 설명하세요.

## 해설

서로 독립인 표준 정규 확률변수들의 제곱합은 $\chi^2$ 분포를 따른다.

$$
Z \sim N(0, 1) \quad \Rightarrow \quad Z^2 \sim \chi^2(\mathrm{df}=1) \quad \Rightarrow \quad \sum_{i=1}^{n}Z^2_i \sim \chi^2(\mathrm{df}=n)
$$

**References**
- [8.5 스튜던트 t분포, 카이제곱분포, F분포 - 데이터 사이언스 스쿨](https://datascienceschool.net/02%20mathematics/08.05%20%EC%8A%A4%ED%8A%9C%EB%8D%98%ED%8A%B8%20t%EB%B6%84%ED%8F%AC,%20%EC%B9%B4%EC%9D%B4%EC%A0%9C%EA%B3%B1%EB%B6%84%ED%8F%AC,%20F%EB%B6%84%ED%8F%AC.html)
- [2.5 카이제곱 분포와 F분포 - Must Learning with R](https://wikidocs.net/34010)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **자유도**: 더한 독립 표준 정규 변수의 개수다. $\chi^2(n)$의 기댓값은 $n$, 분산은 $2n$이다.
- **표본 분산**: 정규 모집단에서 $(n-1)S^2/\sigma^2 \sim \chi^2(n-1)$이다. 표본 평균을 쓰느라 편차의 합이 0이라는 제약이 하나 생겨 자유도가 하나 준다.
- **쓰임**: 정규 모집단의 분산에 대한 신뢰구간과 검정, 그리고 근사적으로 범주형 자료의 적합도·독립성 검정에 쓴다. 감마 분포의 특수한 경우다($\chi^2(n) = \operatorname{Gamma}(k = n/2, \theta = 2)$).

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「카이제곱 분포」_
