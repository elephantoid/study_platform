---
id: eip-sw-c047
topicId: eip-w-swdev-pkg
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.7.3.1
reviewTarget:
  cardId: eip-sw-c048
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

소프트웨어 버전관리 도구의 유형(공유 폴더·클라이언트/서버·분산 저장소)과 주요 용어는 무엇인가?

## 해설

**버전관리**는 소스 코드와 산출물의 변경 이력을 저장해, 동시에 여러 사람이 작업하고 이전 버전으로 되돌릴 수 있게 하는 일이다.

| 유형 | 방식 | 예 |
|---|---|---|
| **공유 폴더** | 개발자가 매일 결과물을 공유 폴더에 복사. 담당자가 비교·통합 | RCS, SCCS |
| **클라이언트/서버** | 중앙 서버 저장소에 이력을 저장. 서버에 접속할 수 없으면 커밋·업데이트처럼 저장소와 통신하는 작업이 멈춘다(작업 복사본 수정은 계속 가능) | CVS, SVN |
| **분산 저장소** | 로컬 저장소와 원격 저장소. 로컬에서 커밋하고 원격에 반영(push) | Git |

**주요 용어**
- **Check-in / Commit**: 변경 내용을 저장소에 반영
- **Check-out**: 저장소에서 파일을 가져옴
- **Import**: 처음으로 저장소에 파일을 넣음 / **Export**: 버전 관리 정보 없이 파일만 내보냄
- **Update**: 저장소의 최신 버전으로 작업 공간을 갱신
- **Branch / Merge**: 분기 / 병합, **Conflict**: 같은 부분을 동시에 고쳐 생긴 충돌
- **Diff**: 두 버전의 차이, **Tag**: 특정 시점에 붙인 이름(릴리스)
