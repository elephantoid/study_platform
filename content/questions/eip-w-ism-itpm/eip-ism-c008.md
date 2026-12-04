---
id: eip-ism-c008
topicId: eip-w-ism-itpm
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.4.2
reviewTarget:
  cardId: eip-ism-c009
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DBMS 의 관리 기능(정의·조작·제어 기능)과 DBA 의 역할은 무엇인가?

## 해설

**DBMS 의 필수 기능**
- **정의 기능(DDL)**: 데이터의 구조(스키마), 타입, 제약조건을 정의한다.
- **조작 기능(DML)**: 데이터를 검색·삽입·수정·삭제한다.
- **제어 기능**: 무결성 유지, 보안·권한 검사, 병행 제어로 데이터를 정확하고 안전하게 유지한다(권한 부여·회수 명령이 DCL 의 GRANT·REVOKE 다).

**DBMS 의 장점**: 데이터 중복 최소화, 데이터 공유, 일관성·무결성 유지, 보안, 표준화, 데이터 독립성. **단점**: 비용, 백업·회복이 복잡, 시스템이 복잡.

**DBA(데이터베이스 관리자)의 역할**: 스키마 정의, 저장 구조와 접근 방법 결정, 보안·권한 관리, 백업·회복 전략 수립, 성능 모니터링과 튜닝, 무결성 제약 관리.

**스키마 3단계**: 외부 스키마(사용자 관점), 개념 스키마(전체 논리 구조), 내부 스키마(물리 저장 구조). 이 분리로 **논리적·물리적 데이터 독립성**을 얻는다.
