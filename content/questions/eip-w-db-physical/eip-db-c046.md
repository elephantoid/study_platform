---
id: eip-db-c046
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.5.3
reviewTarget:
  cardId: eip-db-c047
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

CRUD 분석(CRUD 매트릭스)은 무엇이며 무엇을 찾아내는가?

## 해설

**CRUD 매트릭스**는 행에 **프로세스(업무 기능)**, 열에 **엔터티(테이블)** 를 두고, 칸마다 그 프로세스가 그 데이터를 **C(Create)·R(Read)·U(Update)·D(Delete)** 하는지 표시한 표다. 데이터 모델과 프로세스 모델의 정합성을 확인하는 도구다.

**점검 규칙**
- 모든 엔터티에 **C 가 최소 하나** 있어야 한다. 없으면 데이터를 만드는 프로세스가 빠졌는지, 외부 시스템이 공급하는 데이터인지 확인한다.
- 모든 엔터티에 **R 이 최소 하나** 있어야 한다. 아무도 읽지 않는 데이터는 불필요할 수 있다.
- 모든 프로세스가 적어도 하나의 엔터티에 표시되어야 한다.
- 같은 엔터티를 C 하는 프로세스가 여러 개면 중복이나 책임 분할을 검토한다.

쓰임: 누락된 기능·불필요한 데이터 발견, 테이블마다 접근하는 프로세스 파악(실행 빈도를 더하면 인덱스·분산 설계 근거가 된다), 테스트 케이스 도출.
