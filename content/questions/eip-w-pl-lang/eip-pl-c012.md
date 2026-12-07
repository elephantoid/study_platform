---
id: eip-pl-c012
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.2.3
reviewTarget:
  cardId: eip-pl-c013
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

스크립트 언어의 특징과 대표 언어(서버용·클라이언트용)는 무엇인가?

## 해설

**스크립트 언어**는 사용자가 실행 파일을 미리 만들지 않고 **런타임(인터프리터)이 소스를 읽어 바로 실행**하는 언어다(런타임 안에서 바이트코드로 컴파일하기도 한다, 예: Python). 다른 프로그램이나 환경을 제어하는 데에서 시작했다.

- **특징**: 별도 컴파일 없이 바로 실행해 개발이 빠르다. 대개 **동적 타입**이다(값에 타입이 있고, 같은 변수에 다른 타입의 값을 대입할 수 있다). 실행 속도는 컴파일 언어보다 느릴 수 있다. 소스가 그대로 배포된다.
- **클라이언트 측**: JavaScript(브라우저에서 실행, 웹 화면 동작).
- **서버 측**: PHP, Python, Ruby, Perl, JavaScript(Node.js 실행 환경). ASP·JSP 는 서버에서 동적 웹 페이지를 만드는 기술이다.
- **셸 스크립트**: Bash 등. 운영체제 명령을 자동화한다.

| 언어 | 특징 |
|---|---|
| Python | 들여쓰기로 블록을 구분. 문법이 간결. 데이터 분석·AI |
| JavaScript | 웹 브라우저 표준 스크립트. 이벤트 기반 |
| PHP | 서버 측 웹 개발, HTML 안에 삽입 |
| Perl | 텍스트 처리, 정규 표현식에 강함 |
