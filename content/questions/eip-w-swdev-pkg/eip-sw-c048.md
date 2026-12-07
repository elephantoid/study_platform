---
id: eip-sw-c048
topicId: eip-w-swdev-pkg
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.7.3.2
reviewTarget:
  cardId: eip-sw-c029
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

빌드 자동화 도구(Ant·Maven·Gradle·Jenkins)는 각각 무엇이 특징인가?

## 해설

**빌드**는 소스 코드를 컴파일하고 테스트·패키징해 실행 가능한 결과물을 만드는 과정이다. **빌드 자동화 도구**는 이를 자동화하고, 의존 라이브러리를 관리한다.

| 도구 | 특징 |
|---|---|
| **Ant** | 아파치의 자바 빌드 도구. XML(build.xml). 정해진 규칙이 적어 유연하지만 복잡해지기 쉽다. 의존성 관리는 Ivy 와 조합 |
| **Maven** | 아파치. XML(**pom.xml**). 규칙(관례)과 생명주기가 정해져 있고 **의존성 관리**를 내장 |
| **Gradle** | **Groovy·Kotlin DSL** 스크립트. 증분 빌드·캐시로 빠르다. **안드로이드 스튜디오의 공식 빌드 도구** |
| **Jenkins** | 자바 기반 오픈소스 **CI 서버**. 형상관리 도구와 연동하고 트리거를 설정하면 공유 저장소의 변경을 감지해 빌드·테스트를 자동 실행한다. 웹 UI, 다양한 플러그인 |

CI 도구로는 Jenkins 외에 GitHub Actions, GitLab CI, Travis CI 등이 있다.
