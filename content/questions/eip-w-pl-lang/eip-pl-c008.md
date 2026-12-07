---
id: eip-pl-c008
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.3
reviewTarget:
  cardId: eip-pl-c009
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

변수의 구성(이름·값·타입·주소)과 기억 클래스(자동·정적·전역·레지스터), 명명 규칙은 무엇인가?

## 해설

**변수**는 값을 저장하는 메모리 공간에 붙인 이름이다. 이름·값·타입·주소(위치)·유효 범위(scope)·생존 기간(lifetime)을 갖는다.

**C 의 기억 클래스**

| 기억 클래스 | 위치 | 생존 기간 | 특징 |
|---|---|---|---|
| auto (자동) | 스택 | 블록 실행 동안 | 함수 안 지역 변수의 기본값. 초기화하지 않으면 쓰레기 값 |
| static (정적) | 데이터 영역 | 프로그램 전체 | **값이 함수 호출 사이에 유지**된다. 초기값을 생략하면 0 |
| extern (외부·전역) | 데이터 영역 | 프로그램 전체 | 다른 곳(주로 다른 파일)에 정의된 전역 변수를 참조 |
| register | CPU 레지스터(컴파일러 판단) | 블록 동안 | 빠른 접근을 위한 힌트. 주소 연산자 & 를 쓸 수 없다 |

(위치 열은 흔한 구현의 배치다.)

**명명 규칙(C·Java)**: 영문자·숫자·밑줄(_)로 구성(Java 는 $ 와 한글 같은 유니코드 문자도 가능), 숫자로 시작할 수 없다, 예약어 불가, 대소문자 구분.
표기 관례: 카멜 표기(`userName`), 파스칼 표기(`UserName`), 스네이크 표기(`user_name`), 헝가리안 표기(`nCount`, 타입 접두어).
