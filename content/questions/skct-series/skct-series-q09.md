---
id: skct-series-q09
topicId: skct-series
sourceId: skct-original
type: mcq
difficulty: advanced
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.3
choices:
- '12'
- '13'
- '15'
- '17'
- '21'
answerIndex: 1
reviewTarget:
  cardId: skct-series-c03
status: draft
generation:
  by: codex
  model: gpt-6-luna + claude-opus-5-5
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '1차 Gemini(gemini-4-carbon) 검수 fail: P0 0·P1 1·P2 1 — 반영'
  - Gemini 주간 한도(429, 2026-12-17)로 재검수는 코디네이터 지시에 따라 Claude Sonnet(claude-sonnet-5-5,
    effort high)이 했다. 초안 계열(OpenAI)과는 다르지만, 수정한 Claude Opus 와 같은 벤더다
  - Sonnet 재검수 pass, 남은 P2 일부 반영(재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음 수열에서 물음표에 들어갈 수를 구하라.

$4, 20, 1, 9, 17, 5, 14, 14, 9, 19, 11, ?$

## 해설

정답: ②

3개씩 끊어 각 위치의 항을 따로 보면 첫째 위치는 $4,9,14,19$로 5씩 증가한다. 둘째 위치는 $20,17,14,11$로 3씩 감소하고, 셋째 위치는 $1,5,9,?$로 4씩 증가한다. 따라서 마지막 항은 $9+4=13$이다.

- ① 오답. 셋째 위치 수열의 증가량을 3으로 잘못 읽어 $9+3=12$로 계산한 값이다.
- ② 정답. 셋째 위치 수열의 증가량 4를 적용하면 13이다.
- ③ 오답. 15 는 셋째 수열 공차 4를 그 직전 항인 둘째 수열의 11에 더해 $11+4$ 로 계산한 값이다.
- ④ 오답. 17 은 9에 첫째·둘째 수열의 변화량 크기 5와 3을 더한 값이다.
- ⑤ 오답. 21 은 9에 세 수열 변화량 크기의 합 12를 더한 값이다.
