---
id: skct-logic-q04
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.2.1
choices:
- 민서
- 준호
- 유진
- 하늘
- 조건만으로는 알 수 없다
answerIndex: 1
reviewTarget:
  cardId: skct-logic-c02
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
  - 'Gemini 교차 검수 3회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 1·P1 0·P2 2 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  - 마지막 pass 뒤 P2 표현·난이도 수정만 반영(재검수 안 함)
  at: '2026-12-17'
---

## 문제

민서, 준호, 유진, 하늘이 한 줄로 놓인 네 자리에 한 명씩 앉는다. 자리는 바라보는 사람 기준 왼쪽부터 1~4번이고, 조건의 왼쪽·오른쪽도 같은 기준이다. 다음 조건을 모두 만족할 때 2번 자리에 앉는 사람은 누구인가?

- 하늘은 양 끝자리 중 한 곳에 앉는다.
- 민서는 준호의 바로 왼쪽에 앉는다.
- 유진은 준호보다 오른쪽에 앉는다.
- 민서는 2번 자리에 앉지 않는다.

## 해설

정답: ②

하늘이 1번이면 민서·준호·유진은 2~4번에 앉는다. 민서가 준호 바로 왼쪽이고 유진이 준호보다 오른쪽이려면 민서 2번·준호 3번·유진 4번뿐인데, 민서는 2번에 앉지 않으므로 불가능하다. 따라서 하늘은 4번이고, 1~3번에 민서·준호·유진이 같은 조건으로 앉으면 민서 1번·준호 2번·유진 3번으로 정해진다.

- ① 오답. 민서는 1번이다.
- ② 정답. 준호가 2번이다.
- ③ 오답. 유진은 3번이다.
- ④ 오답. 하늘은 4번이다.
- ⑤ 오답. 네 조건으로 자리가 하나로 정해진다.
