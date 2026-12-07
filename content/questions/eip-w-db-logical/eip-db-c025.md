---
id: eip-db-c025
topicId: eip-w-db-logical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.3
reviewTarget:
  cardId: eip-db-c026
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

논리적 데이터 모델링에서 하는 일(E-R 을 관계 스키마로 변환)은 무엇인가?

## 해설

**논리적 데이터 모델링**은 개념 모델(E-R)을 **특정 데이터 모델(관계형)의 스키마**로 바꾸고, 키와 무결성 제약을 정하고, 정규화하는 단계다.

**변환 규칙**
- 개체 → 테이블, 속성 → 열, 식별자 → 기본키
- **1:1 관계**: 한쪽(보통 참여가 필수인 쪽) 테이블에 상대의 기본키를 외래키로 두고, 그 외래키에 UNIQUE 를 건다(필수 참여면 NOT NULL 도)
- **1:N 관계**: N 쪽 테이블에 1 쪽의 기본키를 외래키로 둔다
- **M:N 관계**: 별도의 관계 테이블을 만든다
- **다중값 속성** → 원래 개체의 기본키를 외래키로 포함한 별도 테이블
- **약한 개체** → 소유 개체의 키를 포함한 복합 기본키
- **슈퍼타입/서브타입** → 하나로 통합 / 서브타입마다 분리 / 1:1 로 각각 분리 중 하나를 고른다

이어서 정규화로 이상 현상을 없애고, 트랜잭션 인터페이스와 무결성 규칙을 정의한다. 아직 특정 DBMS 의 저장 구조는 다루지 않는다.
