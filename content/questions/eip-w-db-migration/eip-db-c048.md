---
id: eip-db-c048
topicId: eip-w-db-migration
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.1.1
reviewTarget:
  cardId: eip-db-c049
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

초기 데이터 구축은 무엇이며 어떤 순서로 진행하는가?

## 해설

**초기 데이터 구축**은 새 시스템을 가동하기 전에 운영에 필요한 데이터를 목표 DB 에 처음으로 채우는 일이다. 기존 시스템 데이터를 옮기는 **데이터 전환**과, 새로 만들어야 하는 **기준(마스터)·코드 데이터 작성**을 함께 포함한다.

**진행 순서**
1. 대상 정의: 원천 시스템, 대상 테이블, 범위(기간·건수)를 정한다.
2. 매핑 정의: 원천 열 → 목표 열의 대응과 변환 규칙(코드 변환, 형식 변환, 기본값)을 정한다.
3. 데이터 정제: 원천의 오류·중복·결측을 찾아 고친다.
4. 전환 프로그램 개발과 **모의 전환(리허설)**: 여러 번 시험 전환해 시간·오류를 측정한다.
5. 본 전환과 **검증**: 건수·합계·표본 대조로 확인한다.

기준 정보(코드, 조직, 상품)를 먼저 넣고 그 기준을 참조하는 거래 데이터를 나중에 넣는다. 참조 무결성 때문이다.
