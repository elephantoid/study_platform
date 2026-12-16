---
id: skct-math-q02
topicId: skct-math
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.3.1.1
choices:
- 300 g
- 400 g
- 500 g
- 625 g
- 800 g
answerIndex: 1
reviewTarget:
  cardId: skct-math-c01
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
  - 'Gemini 교차 검수 1회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 0·P1 0·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  at: '2026-12-17'
---

## 문제

12% 소금물 500 g에 30% 소금물을 더 넣어 20% 소금물을 만들려고 한다. 30% 소금물은 몇 g 넣어야 하는가?

## 해설

정답: ②

처음 소금은 $500×0.12=60$ g. 30% 소금물 $x$ g 을 넣으면 $60+0.3x=0.2(500+x)$, $0.1x=40$, $x=400$ g 이다. 가중평균으로 보면 농도 차가 $20-12=8$, $30-20=10$ 이므로 양의 비는 $500:x=10:8$ 이다.

- ① 오답. 300 g 을 넣으면 $(60+90)÷800=18.75\%$ 로 20%에 못 미친다.
- ② 정답. 용질(소금) 보존식에서 400 g 이 나온다.
- ③ 오답. 500 g 을 넣으면 $(60+150)÷1000=21\%$ 다.
- ④ 오답. 625 g 은 농도 차의 비를 뒤집어 $500:x=8:10$ 으로 계산한 값이다.
- ⑤ 오답. 800 g 을 넣으면 $(60+240)÷1300≈23.1\%$ 다.
