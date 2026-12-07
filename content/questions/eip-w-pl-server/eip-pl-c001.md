---
id: eip-pl-c001
topicId: eip-w-pl-server
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.1.1
reviewTarget:
  cardId: eip-pl-c002
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

개발환경 구축에 필요한 도구(IDE·빌드 도구·형상관리·테스트 도구)와 하드웨어·소프트웨어 환경은 무엇인가?

## 해설

개발환경은 **하드웨어 환경**과 **소프트웨어 환경**으로 나눠 준비한다.

- **하드웨어 환경**: 클라이언트 장비(PC·모바일)와 웹·애플리케이션·DB·파일 서비스를 운영할 서버 장비.
- **소프트웨어 환경**: 운영체제, 웹 서버 소프트웨어, WAS, DBMS, 개발 도구.

**개발 도구 분류**

| 분류 | 하는 일 | 예 |
|---|---|---|
| 요구사항 관리 | 요구사항 수집·추적 | Jira, Redmine |
| 설계·모델링 | UML 설계 | StarUML, Enterprise Architect |
| **IDE** | 편집·빌드·디버깅을 한곳에서 | Eclipse, IntelliJ IDEA (VS Code 는 확장으로 IDE 처럼 쓰는 코드 편집기) |
| **빌드 도구** | 컴파일·패키징 등 빌드 자동화, 의존성 관리 | Ant(의존성은 Ivy 와 조합), Maven, Gradle |
| 테스트 도구 | 단위·통합 테스트 자동화 | JUnit, pytest |
| **형상관리** | 소스 버전과 변경 이력 관리 | Git, SVN, CVS |

도구를 고를 때는 적정성(목적에 맞는가), 효율성, 이식성, 친밀성(팀이 익숙한가), 범용성을 본다.
