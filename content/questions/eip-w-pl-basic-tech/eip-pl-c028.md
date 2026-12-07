---
id: eip-pl-c028
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.3.2
reviewTarget:
  cardId: eip-pl-c029
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DB 서버를 구축할 때 고려할 것(DBMS 선택 기준, 가용성·성능·보안)은 무엇인가?

## 해설

**DBMS 예**: 관계형 Oracle, SQL Server, DB2, Tibero(상용), MySQL, MariaDB, PostgreSQL(오픈소스). NoSQL 은 MongoDB, Redis, Cassandra. 라이선스는 제품별로 확인한다.

**선택 기준**
- **가용성**: 장애 시에도 계속 서비스할 수 있는가(이중화, 클러스터, 복제)
- **성능**: 대용량 데이터·동시 접속 처리 능력, 튜닝 도구
- **상호 호환성**: 지원하는 운영체제, 다른 시스템과의 연동
- **기술 지원**: 공급사·커뮤니티 지원, 참고 자료
- **구축 비용**: 라이선스, 유지보수 비용

**구축 시 점검**: 저장 공간 산정(데이터·인덱스·로그·백업), 메모리·CPU 사양, 백업·복구 전략, 접근 권한과 계정 관리(기본 계정 비활성화), 감사 로그, 네트워크 분리(DB 서버를 내부망에 두고 WAS 만 접근 허용), 커넥션 풀 크기.
