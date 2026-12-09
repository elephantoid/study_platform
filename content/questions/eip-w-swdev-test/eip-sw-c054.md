---
id: eip-sw-c054
topicId: eip-w-swdev-test
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.2.2
reviewTarget:
  cardId: eip-sw-c055
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

테스트 자동화 도구의 유형(정적 분석·테스트 실행·성능 테스트·테스트 통제·하네스)은 무엇인가?

## 해설

**테스트 자동화**는 사람이 반복하던 테스트 절차를 도구로 실행해 시간과 인력을 줄이고 일관성을 높인다. 반복 실행(회귀 테스트)과 대량 부하 테스트에 특히 유리하다.

| 유형 | 하는 일 | 예 |
|---|---|---|
| **정적 분석 도구** | 실행하지 않고 코드의 결함·표준 위반 분석 | PMD, Checkstyle, SonarQube, Cppcheck |
| **테스트 실행 도구** | 스크립트로 테스트를 자동 실행(데이터 주도·키워드 주도) | Selenium, Playwright, JUnit |
| **성능 테스트 도구** | 가상 사용자로 부하를 주고 응답 시간·처리량 측정 | JMeter, LoadRunner, nGrinder |
| **테스트 통제 도구** | 테스트 계획·관리, 형상 관리, 결함 관리 | 테스트 관리 도구, 형상 관리 도구, 결함 추적 도구(Jira) |
| **테스트 하네스 도구** | 테스트 환경·드라이버·스텁·목 제공 | xUnit, JavaTest (Mockito 는 하네스에서 쓸 목·스텁을 만드는 보조 도구) |

**장점**: 반복 비용 감소, 사람의 실수 감소, 객관적 결과, 다중 플랫폼 호환 검사. **단점**: 도구 도입·학습·스크립트 유지 비용, 비공개 상용 도구는 비싸다, 사람의 판단이 필요한 테스트(사용성)는 대체하지 못한다.
