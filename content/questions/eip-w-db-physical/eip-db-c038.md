---
id: eip-db-c038
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.5
reviewTarget:
  cardId: eip-db-c039
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 지역화(locality)는 무엇이며 물리 설계에서 어떻게 활용하는가?

## 해설

**지역성(locality)** 은 프로그램과 질의가 데이터를 고르게 쓰지 않고, **최근에 쓴 것(시간 지역성)** 과 **그 근처(공간 지역성)** 를 다시 쓰는 경향이다. **순차 지역성**(차례로 접근)을 따로 들기도 한다.

물리 설계에서는 함께 쓰는 데이터를 가까이 두어 I/O 와 네트워크 비용을 줄인다.
- 함께 조회되는 행을 같은 블록에 모은다(클러스터링, 클러스터드 인덱스).
- 자주 쓰는 데이터는 버퍼 캐시와 빠른 스토리지에 둔다(핫/콜드 데이터 분리).
- 분산 환경에서는 데이터를 **주로 사용하는 사이트 가까이** 배치한다(지역 분할·복제).
- 기간별 파티셔닝으로 최근 데이터를 한곳에 모은다.

지역성은 운영체제의 워킹 셋·캐시 설계와 같은 원리다. 이 원리 덕분에 작은 캐시로도 높은 적중률을 얻는다.
