---
id: skct-math-q08
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.3
choices:
- '299'
- '300'
- '301'
- '302'
- '303'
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
  - 지적 P2 1건 — 표현·난이도 지적을 반영함(반영 뒤 재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

요금제 A는 기본료 3,200원에 1분당 18원, 요금제 B는 기본료 5,000원에 1분당 12원이다. 통화 시간은 정수 분이며, 요금제 B의 월 요금이 A보다 낮아지는 최소 통화 시간은 몇 분인가?

## 해설

정답: ③
통화 시간을 $m$분이라 하면 B가 더 저렴하려면 $5000+12m<3200+18m$이어야 한다. 정리하면 $1800<6m$, 즉 $m>300$이다. 요금이 같은 300분은 ‘낮아지는’ 조건을 만족하지 않는다. 통화 시간은 정수이므로 최소값은 301분이다. 이때 A는 8,618원, B는 8,612원으로 B가 6원 저렴하다.
- ① 299분을 대입하면 B가 A보다 6원 비싸다.
- ② 두 요금이 같아지는 손익분기점이지만, 더 낮아지는 조건은 만족하지 않는다.
- ③ 손익분기점을 넘는 첫 정수 시간으로 B 요금이 더 낮다.
- ④ 302분이면 B가 12원 저렴하지만 최소가 아니다.
- ⑤ 303분이면 B가 18원 저렴하지만, 301분부터 이미 B가 저렴하므로 최소가 아니다.
