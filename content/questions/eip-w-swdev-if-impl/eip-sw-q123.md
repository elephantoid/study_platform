---
id: eip-sw-q123
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.3.1
choices:
- Selenium
- xUnit
- STAF
- FitNesse
answerIndex: 0
reviewTarget:
  cardId: eip-sw-c063
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: Selenium 공식 문서, https://www.selenium.dev/documentation/webdriver/ (WebDriver,
    언어 바인딩)
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 2차에서 PASS (이전 회차 지적은 모두 반영)
---

## 문제

인터페이스 구현 검증 도구 중, 웹 브라우저를 자동으로 조작해 웹 애플리케이션을 테스트하며 Java·Python·C# 등 여러 언어로 테스트 스크립트를 작성할 수 있는 프레임워크는?

## 해설

정답: ①

- ① 정답. WebDriver 로 여러 브라우저를 자동 조작하며, 공식 언어 바인딩이 Java·Python·C#·Ruby·JavaScript 로 제공된다.
- ② xUnit 은 JUnit·NUnit 처럼 언어별 단위 테스트 프레임워크 묶음이다. 웹 브라우저를 조작하지 않는다.
- ③ STAF 는 분산 환경의 각 장비에서 데몬이 서비스 요청을 처리하는 테스트 자동화 프레임워크다. 브라우저 조작 도구가 아니다.
- ④ FitNesse 는 웹 기반 위키에 테스트 케이스 표를 작성해 실행하는 인수 테스트 프레임워크다.
