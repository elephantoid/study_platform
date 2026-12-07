---
id: eip-pl-c006
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.1
reviewTarget:
  cardId: eip-pl-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

언어별 기본 데이터 타입(정수·실수·문자·논리)과 크기, 형 변환은 어떻게 되는가?

## 해설

| 분류 | C | Java | Python |
|---|---|---|---|
| 정수 | char(1), short(2), int(4), long(4 또는 8), long long(8) 바이트 (흔한 구현의 크기, 표준은 char = 1 만 보장) | byte(1), short(2), **int(4)**, long(8) | int (크기 제한 없음) |
| 실수 | float(4), double(8) | float(4), double(8) | float(배정밀도) |
| 문자 | char (1바이트) | char (**2바이트**, UTF-16 코드 단위 하나) | 길이 1 문자열 |
| 논리 | (C99 `_Bool`/`bool`, 0 이 거짓) | boolean | bool (`True`/`False`) |

- C 의 `char` 는 정수 타입이라 산술에 쓸 수 있다: ASCII 에서 `'A' + 1` 은 66.
- **정수 나눗셈**: C·Java 에서 `7 / 2` 는 3(소수점 버림), Python 에서 `7 / 2` 는 3.5, `7 // 2` 는 3.
- **나머지**: C·Java 는 결과 부호가 피제수를 따른다(`-7 % 2` = -1). Python 은 제수를 따른다(`-7 % 2` = 1).
- **형 변환**: Java 는 언어가 정한 확대 변환(`int` → `long`, `long` → `float` 등)만 대입 때 자동으로 한다. 바이트 크기가 기준은 아니다(`byte` → `char` 는 캐스트 필요). 축소 변환은 보통 캐스트가 필요하고(`(int) 3.9` 는 3, 소수점 버림, `byte b = 42;` 처럼 범위 안 상수는 예외), C 는 대입 시 묵시적으로도 변환된다(`int n = 3.9;` → 3).
