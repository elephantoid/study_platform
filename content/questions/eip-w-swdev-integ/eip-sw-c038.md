---
id: eip-sw-c038
topicId: eip-w-swdev-integ
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.6.2.1
reviewTarget:
  cardId: eip-sw-c039
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

IDE 도구는 무엇이며 어떤 기능을 제공하는가?

## 해설

**IDE(통합 개발 환경)** 는 코딩, 컴파일, 디버깅, 빌드, 배포 같은 개발 작업을 **하나의 프로그램**에서 할 수 있게 한 도구다.

**기능**: 코드 편집(문법 강조, 자동 완성), 컴파일·빌드, **디버깅**(중단점, 단계 실행, 변수 확인), 배포, 형상관리 도구 연동, 리팩토링 지원, 정적 분석 플러그인.

| IDE | 개발사 | 주 언어 |
|---|---|---|
| Eclipse | Eclipse 재단 | Java 등(플러그인) |
| IntelliJ IDEA | JetBrains | Java·Kotlin |
| Visual Studio | Microsoft | C#·C++ 등(.NET 플랫폼 개발) |
| Xcode | Apple | Swift·Objective-C |
| Android Studio | Google | 안드로이드(Java·Kotlin) |

**선택 기준**: 적정성(대상 언어·플랫폼), 효율성(생산성), 이식성, 친밀성(팀의 경험), 범용성, 라이선스·비용.
