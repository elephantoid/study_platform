---
id: eip-db-c024
topicId: eip-w-db-logical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.2
reviewTarget:
  cardId: eip-db-c025
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

E-R 모델의 표기(개체·속성·관계)와 관계의 카디널리티는 어떻게 나타내는가?

## 해설

**E-R(Entity-Relationship) 모델**은 피터 첸(P. Chen)이 제안한 개념적 모델로, 현실을 **개체·속성·관계**로 표현한다.

| 요소 | 첸 표기 |
|---|---|
| 개체(Entity) | 사각형 |
| 약한 개체 | 이중 사각형 |
| 관계(Relationship) | 마름모 |
| 속성(Attribute) | 타원 |
| 기본키 속성 | 속성 이름에 밑줄을 그은 타원 |
| 다중값 속성 | 이중 타원 |
| 유도 속성 | 점선 타원 |
| 연결 | 선(링크) |

- **관계의 카디널리티**: 1:1, 1:N, M:N. 논리 설계에서 M:N 관계는 양쪽 기본키를 외래키로 갖는 **별도의 관계 테이블**로 바꾼다.
- **약한 개체**는 스스로 식별되지 못하고 소유 개체의 키에 의존한다(예: 사원의 부양가족).
- 실무에서는 **IE(까마귀발) 표기법**도 많이 쓴다. 까마귀발 쪽이 "다(N)", 원이 "선택(0)", 막대가 "필수(1)"를 뜻한다.
