---
id: boost-dist-008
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

F 분포는 어떻게 만들어지는 분포인가요? 카이제곱 분포와의 관계와 쓰임을 설명하세요.

## 해설

F 분포는 독립적인 $\chi^2$ 변수의 비가 따르는 분포이다.

$$
Q_1 \sim \chi^2(n_1), \quad Q_2 \sim \chi^2(n_2) \quad \Rightarrow \quad \frac{Q_1/n_1}{Q_2/n_2} \sim F(n_1, n_2)
$$

**References**
- [8.5 스튜던트 t분포, 카이제곱분포, F분포 - 데이터 사이언스 스쿨](https://datascienceschool.net/02%20mathematics/08.05%20%EC%8A%A4%ED%8A%9C%EB%8D%98%ED%8A%B8%20t%EB%B6%84%ED%8F%AC,%20%EC%B9%B4%EC%9D%B4%EC%A0%9C%EA%B3%B1%EB%B6%84%ED%8F%AC,%20F%EB%B6%84%ED%8F%AC.html)
- [2.5 카이제곱 분포와 F분포 - Must Learning with R](https://wikidocs.net/34010)

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **성질**: $X \sim F(n_1, n_2)$이면 $1/X \sim F(n_2, n_1)$이다. $T \sim t(n)$이면 $T^2 \sim F(1, n)$이다.
- **쓰임**: 두 정규 모집단의 분산이 같은지 보는 검정, 분산분석(ANOVA: 집단 간 평균제곱 ÷ 집단 내 평균제곱), 회귀 모형 전체의 유의성 검정에 쓴다. 분자와 분모가 독립이어야 한다는 전제가 중요하다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「F 분포」_
