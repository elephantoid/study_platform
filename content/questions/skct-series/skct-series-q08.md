---
id: skct-series-q08
topicId: skct-series
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.5.1.3
choices:
- '10'
- '11'
- '12'
- '13'
- '14'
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

다음 수열에서 물음표에 들어갈 수를 구하라. 항은 길이가 1, 2, 3, 4인 묶음으로 차례로 배열되어 있다.

$2 \mid 3, 5 \mid 4, 6, 8 \mid 5, 7, 9, ?$

## 해설

정답: ②

묶음 길이는 1, 2, 3, 4로 하나씩 늘어난다. 각 묶음은 앞 묶음보다 시작하는 수가 1 크고, 묶음 안에서는 항이 2씩 커진다. 마지막 묶음은 5에서 시작해 $5,7,9,11$이 된다. 따라서 물음표는 11이다.

- ① 10 은 묶음 안 간격을 1로 본 값이다.
- ② 정답. $9+2=11$.
- ③ 12 는 앞 묶음 마지막 항 8에 네 번째 묶음의 길이 4를 더해 $8+4$ 로 잘못 계산한 값이다.
- ④ 13 은 마지막 묶음 항을 하나 더 있다고 보고 $5+2×4$ 로 계산한 값이다.
- ⑤ 오답. 14 는 마지막 묶음의 첫 항과 끝 항을 더한 $5+9$ 를 다음 항으로 본 값이다.
