---
id: eip-pl-c014
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.1
reviewTarget:
  cardId: eip-pl-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

라이브러리는 무엇이며 언어별 표준 라이브러리(C 헤더·Java 패키지·Python 모듈)는 무엇이 있는가?

## 해설

**라이브러리**는 자주 쓰는 기능을 미리 구현해 모아 둔 코드 묶음이다. 표준 라이브러리(언어에 기본 포함)와 외부 라이브러리(별도 설치)가 있다. 프레임워크와 달리 **내 코드가 라이브러리를 호출**한다.

**C 표준 헤더**

| 헤더 | 기능 |
|---|---|
| stdio.h | 입출력(printf, scanf, fopen) |
| stdlib.h | 메모리 할당(malloc, free), 변환(atoi), 난수(rand), 종료(exit) |
| string.h | 문자열(strlen, strcpy, strcmp, strcat) |
| math.h | 수학 함수(sqrt, pow, abs 는 stdlib.h) |
| time.h | 시간 |
| ctype.h | 문자 판별·변환(isdigit, toupper) |

**Java**: java.lang(기본, 자동 import: String, Math, System), java.util(컬렉션, Scanner), java.io(입출력), java.net(네트워크).
**Python**: `import math`, `os`, `sys`, `random`, `datetime`, `re`(정규식), `json`. 외부 패키지는 pip 로 설치한다(numpy, pandas).
