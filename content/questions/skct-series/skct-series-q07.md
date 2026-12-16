---
id: skct-series-q07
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
- '12'
- '13'
- '36'
- '42'
- '48'
answerIndex: 3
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
  - '1차 Gemini(gemini-4-carbon) 검수 fail: P0 0·P1 1·P2 0 — 반영'
  - Gemini 주간 한도(429, 2026-12-17)로 재검수는 코디네이터 지시에 따라 Claude Sonnet(claude-sonnet-5-5,
    effort high)이 했다. 초안 계열(OpenAI)과는 다르지만, 수정한 Claude Opus 와 같은 벤더다
  - Sonnet 재검수 pass, 남은 P2 일부 반영(재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음 수열에서 물음표에 들어갈 수를 구하라.

$2, 3, 6, 4, 5, 20, 6, 7, ?$

## 해설

정답: ④

세 항씩 묶으면 $(2,3,6)$, $(4,5,20)$, $(6,7,?)$다. 각 묶음에서 셋째 항은 앞의 두 항의 곱이다. 첫째 항끼리, 둘째 항끼리는 각각 2씩 커지는 점도 확인할 수 있다. 따라서 마지막 묶음의 셋째 항은 $6\times7=42$다.

- ① 12 는 $6×2$ 로, 둘째 항 대신 묶음 사이 증가량 2를 곱한 값이다.
- ② 13 은 곱 대신 합 $6+7$ 로 계산한 값이다.
- ③ 36 은 $6×6$ 으로 첫째 항을 두 번 곱한 값이다.
- ④ 정답. $6×7=42$.
- ⑤ 오답. 48 은 마지막 묶음 첫째 항 6에 묶음 간 증가량 2를 더한 8을 곱해 $6×8$ 로 잘못 계산한 값이다.
