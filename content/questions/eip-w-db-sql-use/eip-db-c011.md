---
id: eip-db-c011
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.2
reviewTarget:
  cardId: eip-db-c012
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

관계형 데이터 모델의 구성 요소(릴레이션·튜플·속성·도메인)와 차수·카디널리티는 무엇인가?

## 해설

관계형 모델은 데이터를 **2차원 표(릴레이션)** 로 표현한다.

| 용어 | 뜻 | 테이블 용어 |
|---|---|---|
| 릴레이션 | 같은 구조의 튜플 집합 | 테이블 |
| 튜플 | 릴레이션의 한 행 | 행, 레코드 |
| 속성(attribute) | 릴레이션의 한 열 | 열, 컬럼 |
| 도메인 | 한 속성이 가질 수 있는 **원자값의 집합** | 데이터 타입 + 허용 범위 |
| **차수(degree)** | 속성의 수 | 열 개수 |
| **카디널리티(cardinality)** | 튜플의 수 | 행 개수 |

- **릴레이션 스키마**는 이름과 속성의 정의(구조, 정적)이고, **릴레이션 인스턴스**는 어느 시점에 들어 있는 튜플 집합(내용, 동적)이다.
- **릴레이션의 특성**: 튜플은 모두 다르다(중복 없음). 튜플 사이에 순서가 없다. 속성 사이에도 순서가 없다. 속성값은 원자값이다(더 나눌 수 없다).
