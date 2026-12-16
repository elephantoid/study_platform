---
id: skct-logic-c03
topicId: skct-logic
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.1.2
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
  at: '2026-12-17'
---

## 문제

조건 명제 연쇄 유형은 어떻게 푸는가?

## 해설

조건 명제 연쇄는 ‘A이면 B이다’ 꼴의 조건을 이어서 반드시 성립하는 결론을 찾는 유형이다. 먼저 각 문장에서 조건과 결과를 구분하고, 한 문장의 결과가 다른 문장의 조건과 같을 때 연결한다. A이면 B, B이면 C라면 A이면 C다. 대우도 함께 활용한다. A이면 B의 대우는 B가 아니면 A가 아니다. 다만 B이면 A라는 역이나 A가 아니면 B가 아니라는 이는 원래 조건만으로 나오지 않는다. 예를 들어 ‘교육을 이수하면 출입 권한을 갱신한다’에서 ‘갱신하지 않으면 교육을 이수하지 않았다’는 대우지만, ‘교육을 이수하지 않으면 갱신하지 않는다’는 이(裏) 명제다. 보기에는 조건의 방향을 바꾼 문장이 자주 섞이므로, 연결된 화살표를 간단히 적고 대우와 역을 구별하면 시간을 아낄 수 있다. 반드시 참인 결론은 주어진 전제와 대우만으로 예외 없이 도출되는지, 반드시 거짓인 문장은 전제와 양립할 수 없는지 확인한다.
