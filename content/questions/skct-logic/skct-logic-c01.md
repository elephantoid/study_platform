---
id: skct-logic-c01
topicId: skct-logic
sourceId: skct-original
type: concept
difficulty: intermediate
roles:
- skct
examStandards:
- skct-2026
syllabusRefs:
- 1.4.1.1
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
  at: '2026-12-17'
---

## 문제

삼단논법·대우 유형은 어떻게 푸는가?

## 해설

먼저 전제의 방향과 범위를 기호나 짧은 문장으로 정리한다. ‘모든 A는 B’는 A가 B에 포함된다는 뜻이지, B가 A에 포함된다는 뜻은 아니다. ‘A이면 B’가 참일 때 대우인 ‘B가 아니면 A도 아니다’는 반드시 참이지만, 역(逆)인 ‘B이면 A’와 이(裏)인 ‘A가 아니면 B도 아니다’는 보장되지 않는다. 이어서 전제들을 연결해 결론이 모든 경우에 성립하는지 확인한다. 예를 들어 ‘모든 고래는 포유류이고, 모든 포유류는 동물’이면 ‘모든 고래는 동물’이 따라온다. 일부가 존재한다는 전제가 없으면 ‘어떤 A는 B’ 같은 존재 결론을 만들지 않는다. 시간 절약을 위해 포함 관계는 화살표로 잇고, 부정이 나오면 대우를 먼저 확인한다. 보기에서는 주어와 술어가 뒤집힌 역추론, ‘일부’를 ‘모두’로 바꾸는 범위 혼동을 경계한다.
