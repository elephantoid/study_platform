---
id: eip-db-c033
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.5
reviewTarget:
  cardId: eip-db-c034
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

접근통제 모델 DAC·MAC·RBAC 는 어떻게 다른가?

## 해설

| 모델 | 권한을 정하는 기준 | 정하는 사람 | 예 |
|---|---|---|---|
| **DAC** (임의적 접근통제) | 사용자(주체)의 **신원** | 객체의 **소유자**가 임의로 | SQL GRANT/REVOKE, 파일 권한 |
| **MAC** (강제적 접근통제) | 주체의 **보안 등급**과 객체의 **민감도 레이블** | **시스템(관리자)** 이 강제 | 군사 시스템, 벨-라파둘라 모델 |
| **RBAC** (역할 기반 접근통제) | 사용자에게 부여된 **역할(직무)** | 중앙 관리자 | 인사팀 역할, DB ROLE |

- MAC 의 **벨-라파둘라(BLP)** 모델은 기밀성을 위해 "No Read Up, No Write Down" 을 지킨다. **비바(Biba)** 모델은 무결성을 위해 "No Read Down, No Write Up" 을 지킨다.
- RBAC 는 인사 이동 때 역할만 바꾸면 되므로 관리가 쉽다. 최소 권한 원칙과 직무 분리를 적용하기 좋다.
- DB 에서는 GRANT·REVOKE 와 역할(ROLE 을 만들어 권한을 묶은 뒤 부여), 뷰로 접근을 통제하고, 감사 로그로 접근 활동을 기록한다.
