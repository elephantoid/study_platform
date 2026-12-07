---
id: eip-pl-c002
topicId: eip-w-pl-server
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.1.2
reviewTarget:
  cardId: eip-pl-c003
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서버 개발 프레임워크는 무엇이며 어떤 특징(모듈화·재사용·확장성·제어의 역전)을 갖는가?

## 해설

**프레임워크**는 애플리케이션 개발에 공통으로 필요한 구조와 기능을 미리 만들어 둔 **반제품** 소프트웨어다. 개발자는 정해진 틀 안에 업무 코드만 채운다.

- **대표 서버 프레임워크**: Spring(자바), Node.js 기반 Express, Django·Flask(파이썬), Ruby on Rails, ASP.NET, Codeigniter(PHP).
- **특징**: 모듈화(구성 요소 분리), 재사용성, 확장성, 유지보수 용이, 개발 생산성 향상.
- **제어의 역전(IoC)**: 라이브러리는 내 코드가 호출하지만, 프레임워크는 주요 실행 흐름을 관리하며 필요한 시점에 **내 코드를 호출**한다. Spring 의 IoC 컨테이너는 객체 생성과 의존성 주입도 맡는다.
- **의존성 주입(DI)**: 객체가 필요한 의존 객체를 직접 만들지 않고 외부(컨테이너)에서 넣어 준다. 결합도를 낮춘다.
- **MVC 패턴**: Model(데이터·업무 로직), View(화면), Controller(요청 처리·흐름 제어)를 나눈다. 대부분의 웹 프레임워크가 이 구조를 쓴다.
- 전자정부 표준프레임워크는 Spring 기반의 국내 공공 표준이다.
