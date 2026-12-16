---
id: skct-logic-q10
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
- 반출대장에 기록된 문서이면 외부 반출 승인을 받았다.
- 외부 반출 승인을 받지 않은 문서이면 개인정보 검토를 거치지 않았다.
- 반출대장에 기록된 문서이면 보안 책임자의 확인을 받지 않았다.
- 보안 책임자의 확인을 받은 문서이면 외부 반출 승인을 받았다.
- 외부 반출 승인을 받은 문서이면 반출대장에 기록된다.
answerIndex: 4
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
  - 지적 P2 1건 — 표현·난이도 지적을 반영함(반영 뒤 재검수 안 함)
  - 정답은 pipeline/tests/test_skct_answers.py 가 문제 조건에서 코드로 다시 계산한다
  at: '2026-12-17'
---

## 문제

다음 전제가 모두 참일 때, 반드시 참인 것은 무엇인가?

- 외부 반출 승인을 받은 문서이면 개인정보 검토를 거친다.
- 개인정보 검토를 거친 문서이면 보안 책임자의 확인을 받는다.
- 보안 책임자의 확인을 받은 문서이면 반출대장에 기록된다.

## 해설

정답: ⑤
승인 → 개인정보 검토 → 보안 책임자 확인 → 반출대장 기록으로 조건이 세 단계 이어진다. 따라서 승인을 받은 문서는 반출대장에 기록된다.

- ① 반출대장 기록에서 승인으로 거슬러 올라가는 역은 전제만으로 나오지 않는다.
- ② 승인을 받지 않았더라도 개인정보 검토를 마칠 수 있다. 대우는 ‘검토를 거치지 않았으면 승인을 받지 않았다’이다.
- ③ 전제는 확인을 받으면 대장에 기록한다는 조건이다. 기록된 경우 확인 여부를 반대로 추론할 수 없다.
- ④ 확인에서 승인으로 되돌아가는 추론은 주어진 조건의 방향과 반대다.
- ⑤ 세 전제를 순서대로 연결한 결과라 반드시 참이다.
