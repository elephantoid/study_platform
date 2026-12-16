---
id: skct-logic-q07
topicId: skct-logic
sourceId: skct-original
type: mcq
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.1.2
choices:
- 출입 권한을 갱신한 직원이면 야간 근무를 신청했다.
- 당직표에 이름을 올리지 않은 직원이면 야간 근무를 신청하지 않았다.
- 야간 근무를 신청한 직원이면 출입 권한을 갱신한다.
- 당직표에 이름을 올린 직원이면 보안 교육을 이수하지 않았다.
- 야간 근무를 신청하지 않은 직원이면 당직표에 이름을 올리지 않는다.
answerIndex: 2
reviewTarget:
  cardId: skct-logic-c03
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

다음 전제가 모두 참일 때, 반드시 참인 것은 무엇인가?

- 야간 근무를 신청한 직원이면 보안 교육을 이수한다.
- 보안 교육을 이수한 직원이면 출입 권한을 갱신한다.
- 출입 권한을 갱신하지 않은 직원이면 당직표에 이름을 올리지 않는다.

## 해설

정답: ③
야간 근무 신청에서 보안 교육 이수로, 다시 출입 권한 갱신으로 조건이 이어진다. 따라서 야간 근무를 신청하면 출입 권한을 갱신한다.

- ① 권한 갱신에서 야간 근무 신청으로 거꾸로 추론했다. 전제는 그 역을 보장하지 않는다.
- ② 당직표에 이름을 올리지 않았다는 사실만으로 야간 근무 신청 여부를 알 수 없다.
- ③ 야간 근무 신청 → 교육 이수 → 권한 갱신으로 이어져 반드시 참이다.
- ④ 당직표 등재는 권한 미갱신 시 등재하지 않는다는 조건의 대우로 권한 갱신을 뜻할 뿐, 교육 미이수를 뜻하지 않는다.
- ⑤ 야간 근무를 신청하지 않았다는 사실만으로 당직표 등재 여부가 결정되지 않는다.
