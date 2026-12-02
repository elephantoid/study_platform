---
id: eip-db-c023
topicId: eip-w-db-logical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.1
reviewTarget:
  cardId: eip-db-c024
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 모델의 구성 요소와, 개념·논리·물리 모델링은 어떻게 다른가?

## 해설

**데이터 모델**은 현실 세계를 DB 에 표현하기 위한 개념 도구다. 구성 요소는 세 가지다.
- **구조(structure)**: 개체 타입과 그 관계(정적 성질)
- **연산(operation)**: 데이터를 처리하는 방법(동적 성질)
- **제약조건(constraint)**: 데이터가 지켜야 할 논리적 제약

**데이터베이스 설계 순서**: 요구사항 분석 → **개념적 설계** → **논리적 설계** → **물리적 설계** → 구현

| 단계 | 산출물 | 특징 |
|---|---|---|
| 개념적 | E-R 다이어그램(개념 스키마) | DBMS 와 무관. 개체·속성·관계를 찾는다 |
| 논리적 | 관계 스키마(테이블·키·정규화) | 특정 데이터 모델(관계형)에 맞춘다. 트랜잭션 인터페이스를 설계한다 |
| 물리적 | 저장 구조·인덱스·파티션·접근 경로 | 특정 DBMS 와 하드웨어에 맞춘다. 성능을 고려한다 |

"DBMS 와 무관 → 데이터 모델에 종속 → 특정 DBMS 에 종속" 순으로 구체화된다고 기억하면 된다.
