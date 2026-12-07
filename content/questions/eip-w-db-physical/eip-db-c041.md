---
id: eip-db-c041
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.3.3
reviewTarget:
  cardId: eip-db-c042
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

물리 모델에서 쓰는 키의 종류(기본키·대리키·복합키·외래키·유일키)와 선택 기준은 무엇인가?

## 해설

| 키 | 설명 |
|---|---|
| **기본키(PK)** | 행을 대표로 식별하는 키. NOT NULL + UNIQUE |
| **복합키** | 두 개 이상의 열로 이루어진 키(수강의 (학번, 과목코드)) |
| **자연키(본질 식별자)** | 업무에서 원래 쓰는 값(사업자번호) |
| **대리키(인조 식별자)** | 업무 의미가 없는 값(일련번호·UUID 등). 자연키가 길거나 바뀔 수 있을 때 쓴다 |
| **외래키(FK)** | 다른(또는 같은) 테이블의 PK(또는 유일키)를 참조 |
| **유일키(UK)** | `UNIQUE` 제약으로 값의 중복을 막는 열(조합). 기본키로 뽑히지 않은 후보키(**대체키**)는 보통 `UNIQUE` + `NOT NULL` 로 구현한다 |

**기본키 선택 기준**
- 값이 **바뀌지 않아야** 한다(바뀌면 참조하는 FK 까지 고쳐야 한다).
- 짧고 단순해야 한다(인덱스·조인 비용).
- 반드시 값이 있어야 한다(NULL 불가).
- 대리키를 PK 로 쓰면 자연키에 UNIQUE 제약을 따로 걸어 중복을 막는다.
