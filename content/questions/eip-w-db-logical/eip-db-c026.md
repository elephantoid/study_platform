---
id: eip-db-c026
topicId: eip-w-db-logical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.4
reviewTarget:
  cardId: eip-db-c027
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

정규화는 왜 하며, 이상 현상과 함수 종속은 무엇인가?

## 해설

**정규화**는 중복을 줄이고 **이상(anomaly) 현상**을 없애기 위해 릴레이션을 함수 종속에 맞게 분해하는 과정이다. 분해는 정보를 잃지 않아야 하고(무손실 분해), 가능하면 함수 종속도 보존해야 한다(BCNF 분해는 종속 보존을 항상 보장하지는 못한다).

**이상 현상**
- 삽입 이상: 원치 않는 값까지 함께 넣어야 삽입할 수 있다(과목이 없으면 학생을 등록할 수 없다).
- 삭제 이상: 한 정보를 지우면 다른 정보까지 연쇄로 사라진다.
- 갱신 이상: 중복된 값 중 일부만 고쳐 데이터가 불일치한다.

**함수 종속 X → Y**: X 값 하나에 Y 값이 하나로 정해진다(학번 → 이름).
- **완전 함수 종속**: Y 가 X 전체에 종속되고, X 의 일부에는 종속되지 않는다.
- **부분 함수 종속**: 복합키의 일부에만 종속된다. 2NF 에서 없앤다.
- **이행 함수 종속**: X → Y, Y → Z 일 때 X → Z. 3NF 에서는 슈퍼키가 아닌 결정자 Y 에 비주요 속성 Z 가 (자명하지 않게) 종속되는 경우, 즉 키 → Y → Z 의 이행 종속을 없앤다.

정규화 단계와 각 단계의 조건은 다음 개념 카드에서 정리한다.
