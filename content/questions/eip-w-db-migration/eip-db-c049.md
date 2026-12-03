---
id: eip-db-c049
topicId: eip-w-db-migration
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.1.2
reviewTarget:
  cardId: eip-db-c050
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

ETL(추출·변환·적재)은 각 단계에서 무엇을 하며, ELT 와는 어떻게 다른가?

## 해설

**ETL** 은 여러 원천 시스템의 데이터를 목표 DB(데이터 웨어하우스, 신규 시스템)로 옮기는 3단계 처리다.

| 단계 | 하는 일 |
|---|---|
| **추출(Extraction)** | 원천에서 데이터를 꺼낸다. 전체 추출 또는 변경분 추출(수정 시각·증가 키 비교, 또는 로그·트리거로 삽입·수정·삭제를 잡는 CDC) |
| **변환(Transformation)** | 정제(오류·중복 제거), 표준화(코드·형식 통일), 통합, 집계·파생값 계산, 키 매핑 |
| **적재(Loading)** | 목표 DB 에 넣는다. 전체 적재 또는 증분 적재. 대량 적재(bulk load)로 속도를 낸다 |

- **ELT** 는 먼저 목표 시스템(클라우드 DW 등)에 적재한 뒤 그 안의 연산 능력으로 변환한다.
- 변환 규칙은 매핑 정의서로 관리하고, 적재 후 건수·합계로 검증한다.
- 실패에 대비해 재실행해도 결과가 같도록(멱등) 설계한다.
