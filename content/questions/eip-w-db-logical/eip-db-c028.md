---
id: eip-db-c028
topicId: eip-w-db-logical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.5
reviewTarget:
  cardId: eip-db-c020
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

논리 데이터 모델의 품질은 무엇으로 검증하는가?

## 해설

논리 모델이 완성되면 **요구사항을 빠짐없이, 중복 없이, 규칙에 맞게** 표현했는지 검증한다. 검토 관점은 다음과 같다.

- **정확성**: 요구사항과 업무 규칙을 정확히 반영했는가. 관계 카디널리티와 선택성이 맞는가.
- **완전성**: 필요한 개체·속성·관계가 모두 있는가. 정의(설명)가 비어 있지 않은가.
- **준거성(표준 준수)**: 명명 규칙, 표준 용어·도메인, 데이터 표준을 지켰는가.
- **최신성**: 바뀐 요구사항이 반영되었는가.
- **일관성**: 같은 데이터가 여러 곳에서 다르게 정의되지 않았는가(동음이의어·이음동의어가 없는가).
- **활용성**: 업무 변화에 유연하게 대응할 수 있는가.

점검 방법은 정규화 여부 확인, 식별자(기본키) 적정성, 관계와 외래키 일치, CRUD 매트릭스로 프로세스와의 정합성 확인 등이다.
