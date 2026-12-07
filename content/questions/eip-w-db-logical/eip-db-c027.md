---
id: eip-db-c027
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
  cardId: eip-db-c026
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

정규형(1NF → 2NF → 3NF → BCNF → 4NF → 5NF)마다 무엇을 없애는가?

## 해설

| 정규형 | 조건(이전 단계 만족 + …) |
|---|---|
| 1NF | 모든 속성값이 **원자값**이다(반복 그룹·다중값 없음) |
| 2NF | **부분 함수 종속 제거**. 모든 비주요 속성이 (모든) 후보키에 완전 함수 종속 |
| 3NF | **이행 함수 종속 제거**. 비주요 속성이 기본키에 이행적으로 종속되지 않음 |
| BCNF | **모든 결정자가 후보키**다(엄밀히는 자명하지 않은 함수 종속의 결정자가 슈퍼키) |
| 4NF | **다치 종속(MVD) 제거**. 자명하지 않은 모든 다치 종속 X ↠ Y 의 결정자 X 가 슈퍼키다 |
| 5NF | **조인 종속 제거**. 모든 조인 종속이 후보키를 통해서만 성립 |

- 외우는 순서: "**원·부·이·결·다·조**" (원자값 → 부분 종속 → 이행 종속 → 결정자 → 다치 종속 → 조인 종속).
- 후보키가 모두 단일 속성인 릴레이션은 부분 종속이 생길 수 없으므로 1NF 이면 곧 2NF 다(기본키가 단일 속성이어도 다른 복합 후보키가 있으면 따로 확인한다).
- 실무에서는 보통 3NF 또는 BCNF 까지 정규화하고, 성능 때문에 필요한 곳만 반정규화한다.
