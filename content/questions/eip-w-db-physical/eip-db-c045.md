---
id: eip-db-c045
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.5.2
reviewTarget:
  cardId: eip-db-c046
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

물리 E-R 다이어그램(물리 ERD)은 논리 ERD 와 무엇이 다른가?

## 해설

**물리 ERD** 는 특정 DBMS 에 만들 실제 객체를 그린 다이어그램이다. 논리 ERD 의 이름과 관계를 DBMS 의 규칙에 맞게 구체화한다.

| 논리 ERD | 물리 ERD |
|---|---|
| 엔터티 | 테이블 |
| 속성 | 칼럼(데이터 타입·길이·NULL 여부 포함) |
| 주식별자 / 보조 식별자 | 기본키(PK) / UNIQUE 제약 |
| 관계 | 외래키(FK) 제약 |
| 업무 용어 이름(한글 가능) | DBMS 명명 규칙에 맞는 물리 이름 |
| – | 인덱스, 파티션, 반정규화로 생긴 테이블·칼럼, 뷰 |

M:N 관계는 물리 ERD 에서는 반드시 교차 테이블로 나타난다. 물리 ERD 를 바탕으로 DDL 스크립트를 생성하고, 테이블 정의서·인덱스 정의서와 함께 검토한다.
