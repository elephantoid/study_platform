---
id: eip-db-c035
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.2
reviewTarget:
  cardId: eip-db-c036
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DB 클러스터링(데이터 클러스터링)은 무엇이며, 시스템 클러스터링과는 어떻게 다른가?

## 해설

시험에서 "클러스터링"은 두 가지 뜻으로 쓰인다.

1. **데이터(테이블) 클러스터링**: 함께 조회되는 행을 **물리적으로 같은 블록에 모아** 저장하는 물리 설계 기법이다.
   - **클러스터드 인덱스**: 행을 인덱스 키 순서대로 저장한다. 범위 검색이 빠르고, 테이블당 하나만 둘 수 있다.
   - **인덱스 클러스터 / 해시 클러스터**: 조인 키가 같은 여러 테이블의 행을 한 블록에 모아 조인 I/O 를 줄인다.
   - 조회는 빨라지지만 입력·수정 때 위치를 맞춰야 해 쓰기 성능이 떨어진다. 데이터 분포가 고르지 않으면 블록이 넘친다.
2. **시스템(서버) 클러스터링**: 여러 서버를 묶어 하나처럼 운영하는 고가용성 구성이다.
   - **공유 디스크(shared disk)**: 모든 노드가 같은 스토리지를 쓴다(오라클 RAC).
   - **비공유(shared nothing)**: 노드마다 자기 데이터를 갖고 나눠 처리한다.
   - 장애 조치(페일오버)와 부하 분산이 목적이다.
