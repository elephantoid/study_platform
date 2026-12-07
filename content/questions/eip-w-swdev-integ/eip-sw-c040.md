---
id: eip-sw-c040
topicId: eip-w-swdev-integ
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.6.2.3
reviewTarget:
  cardId: eip-sw-c041
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

형상관리는 무엇이며 형상관리 절차와 도구(CVS·SVN·Git)는 어떻게 다른가?

## 해설

**형상관리(SCM)** 는 소프트웨어 생명주기에서 코드·문서·설정 등 관리 대상 산출물을 **형상 항목으로 식별하고, 그 변경을 통제·기록**하며 요구사항을 지키는지 검증하는 활동이다. 누가·언제·무엇을 왜 바꿨는지 추적하고, 이전 상태로 되돌릴 수 있게 한다. 유지보수 단계뿐 아니라 **개발 전 과정**에 적용한다.

**형상관리 절차**
1. **형상 식별**: 관리 대상(형상 항목)을 정하고 이름·버전을 붙인다.
2. **형상 통제**: 변경 요청을 검토·승인(형상 통제 위원회, CCB)해 기준선(Baseline)에 반영한다.
3. **형상 감사**: 기준선의 무결성과 변경이 제대로 됐는지 검토·승인한다.
4. **형상 기록(상태 보고)**: 변경 사항과 결과를 기록·보고한다.

**도구**

| 도구 | 방식 | 특징 |
|---|---|---|
| CVS | 중앙 집중형 | 오래된 도구 |
| SVN | 중앙 집중형 | 중앙 저장소에 커밋. 팀에서는 보통 서버를 통해 접근한다 |
| **Git** | **분산형** | 각자 로컬 저장소를 둔다(일반 복제면 전체 이력). 오프라인 커밋, 빠른 브랜치 |

주요 용어: Repository(저장소), Checkout(SVN: 작업 복사본 만들기, Git: 브랜치 전환·파일 복원), Commit(변경 기록), Update(최신으로), Branch(분기), Merge(병합), Diff(차이).
