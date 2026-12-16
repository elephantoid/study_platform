---
id: eip-sw-q108
topicId: eip-w-swdev-req
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.1.1.2
choices:
- 합성(composition)
- 집합(aggregation)
- 연관(association)
- 의존(dependency)
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c002
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

온라인 쇼핑 시스템에서 `주문` 클래스가 `주문항목` 객체들을 포함하고, 주문이 삭제되면 해당 주문에 속한 주문항목도 함께 삭제된다. 이 관계를 나타내는 UML 관계는?

## 해설

정답: ①

- ① 정답. 합성은 강한 전체·부분 관계로, 부분의 생명주기가 전체에 종속된다.
- ② 집합은 전체와 부분의 관계지만 부분 객체가 전체와 독립적으로 존재할 수 있다.
- ③ 연관은 클래스 간 구조적 연결을 나타내며 생명주기 종속을 뜻하지 않는다.
- ④ 의존은 한 요소의 변경이 다른 요소에 영향을 줄 수 있는 사용 관계다.
