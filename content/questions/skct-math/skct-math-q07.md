---
id: skct-math-q07
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.3
choices:
- '10'
- '11'
- '12'
- '13'
- '14'
answerIndex: 2
reviewTarget:
  cardId: skct-math-c04
status: draft
generation:
  by: codex
  model: gpt-6-luna + claude-opus-5-5
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 'Gemini 교차 검수 1회(2026-12-17, 생성 계열 OpenAI 와 다름): pass'
  - 지적 P2 0건
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

문구점에서 A상품은 개당 9,000원, B상품은 개당 6,000원이다. A상품을 적어도 3개 포함해 총 86,000원 이하로 구매할 때, 살 수 있는 상품의 최대 개수는 몇 개인가? 상품은 낱개로만 구매한다.

## 해설

정답: ③
A상품을 $a$개, B상품을 $b$개라 하면 $a\ge3$, $9a+6b\le86$ (천 원 단위)다. 총개수 $a+b$를 최대화하려면 비싼 A상품은 최소인 3개로 두고 나머지를 B상품으로 채운다. A상품 3개의 비용은 27,000원이고 남은 59,000원으로 B상품 9개를 살 수 있다. 총 12개이며 비용은 81,000원이다. 13개를 사려면 A 3개와 B 10개가 최소 조합인데 비용이 87,000원이므로 불가능하다.
- ① 10개는 A 3개·B 7개(69,000원)처럼 예산을 다 쓰지 않은 조합이다.
- ② 남은 예산으로 B상품을 8개만 살 수 있다고 계산해 1개를 덜 센 경우다.
- ③ A 3개와 B 9개를 사면 81,000원으로 조건을 만족한다.
- ④ A상품 최소 수량을 반영해도 13개에는 최소 87,000원이 들어 예산을 넘는다.
- ⑤ 14개는 A상품 최소 3개 조건을 무시하고 86,000원을 B상품 가격으로만 나눈($86÷6≈14.3$) 값이다.
