---
id: eip-db-c044
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.5.1
reviewTarget:
  cardId: eip-db-c045
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

물리 데이터 모델의 품질 기준은 무엇인가?

## 해설

물리 모델은 **논리 모델을 빠짐없이 옮겼는지**, 그리고 **대상 DBMS 위에서 성능·보안·관리 요구를 충족하는지**를 검토한다.

- **정확성**: 논리 모델의 엔터티·속성·관계가 테이블·칼럼·제약으로 정확히 바뀌었는가.
- **완전성**: 필요한 테이블·칼럼·제약·인덱스가 빠짐없이 정의되었는가.
- **준거성**: 명명 규칙, 표준 타입·길이, 데이터 표준을 지켰는가.
- **최신성**: 바뀐 요구사항과 현재 운영 구조를 반영했는가.
- **일관성**: 같은 의미의 칼럼이 테이블마다 같은 타입·길이를 갖는가.
- **활용성**: 모델을 이해하기 쉬운가, 업무 변화에 유연한가, SQL 이 효율적으로 실행되도록 인덱스·파티션·반정규화가 설계되었는가.

검토 활동: 물리 E-R 다이어그램 확인, 테이블·인덱스 정의서 검토, CRUD 분석으로 누락된 처리 확인, 주요 SQL 의 실행 계획 점검, 용량 산정 확인.
