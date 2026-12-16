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
