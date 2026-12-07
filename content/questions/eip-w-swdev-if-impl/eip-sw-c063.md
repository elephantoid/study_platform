---
id: eip-sw-c063
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.3.1
reviewTarget:
  cardId: eip-sw-c064
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 구현 검증에 쓰는 설계 산출물과 검증 도구·감시 도구는 무엇인가?

## 해설

**인터페이스 구현 검증**은 구현된 인터페이스가 **설계 산출물(인터페이스 정의서·명세서, 데이터 표준)** 대로 동작하는지 확인하는 일이다.

**설계 산출물 활용**: 인터페이스 명세서의 송수신 항목·형식·오류 처리 규정을 기준으로 테스트 케이스를 만들고, 실제 송수신 결과와 대조한다. 요구사항 추적 매트릭스로 누락 여부를 본다.

**인터페이스 구현 검증 도구**
| 도구 | 특징 |
|---|---|
| **xUnit** | 다양한 언어의 단위 테스트 프레임워크(JUnit, NUnit, CppUnit) |
| **STAF** | 서비스 호출·컴포넌트 재사용 등 다양한 환경을 지원하는 테스트 프레임워크. 각 테스트 대상 분산 환경에 데몬을 둔다 |
| **FitNesse** | 웹 기반 테스트 케이스 설계·실행·결과 확인 |
| **NTAF** | FitNesse 의 협업 기능과 STAF 의 재사용·확장성을 통합(NHN) |
| **Selenium** | 웹 애플리케이션 테스트 프레임워크(여러 브라우저·언어) |
| **watir** | Ruby 기반 웹 애플리케이션 테스트 |

**감시 도구**: APM(Scouter, Jennifer)으로 운영 중 인터페이스의 동작·성능을 모니터링한다.
