---
id: skct-series-q04
topicId: skct-series
sourceId: skct-original
type: mcq
difficulty: basic
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.2
choices:
- '104'
- '108'
- '110'
- '112'
- '114'
answerIndex: 2
reviewTarget:
  cardId: skct-series-c02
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
  - 'Gemini 교차 검수 2회(2026-12-17, 생성 계열 OpenAI 와 다름): 마지막 판정 pass'
  - 지적 P0 0·P1 1·P2 1 — P0·P1 은 모두 반영 후 재검수, P2 는 표현·난이도 위주로 일부 반영
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다(추리 문항은 전수 탐색)
  - 마지막 pass 뒤 P2 표현·난이도 수정만 반영(재검수 안 함)
  at: '2026-12-17'
---

## 문제

다음 수열의 빈칸(?)에 들어갈 수를 고르시오.

$6, 10, 16, 26, 42, 68, ?$

## 해설

정답: ③
각 항은 바로 앞의 두 항의 합이다. $42+68=110$이므로 빈칸은 110이다.
- ① 오답. 104 는 $68+36$ 처럼 앞의 두 항 합(110)이 아니다.
- ② 오답. 108 은 앞의 두 항 합보다 2 작다.
- ③ 정답. $42+68=110$.
- ④ 오답. 112 는 앞의 두 항 합보다 2 크다.
- ⑤ 오답. 114 는 앞의 두 항 합보다 4 크다.
