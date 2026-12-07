---
id: eip-db-c013
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.4
reviewTarget:
  cardId: eip-db-c014
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

테이블을 설계할 때 정할 것(데이터 타입, NULL, 기본값, 제약)은 무엇이며, CHAR 와 VARCHAR 는 어떻게 다른가?

## 해설

테이블 하나를 만들 때는 열마다 **이름·데이터 타입·NULL 허용·기본값·제약**을 정하고, 테이블 단위로 **기본키·외래키·저장 옵션**을 정한다.

- **문자 타입**: `CHAR(n)` 은 고정 길이라 짧은 값도 n 자리를 차지하고 남는 칸은 공백으로 채운다(코드처럼 길이가 일정한 값에 맞다). `VARCHAR(n)` 은 가변 길이라 실제 길이만큼만 저장한다.
- **숫자 타입**: 정수(`INT`, `BIGINT`), 고정소수점(`DECIMAL(p,s)`: 금액처럼 오차가 없어야 하는 값), 부동소수점(`FLOAT`).
- **날짜·시간 타입**: `DATE`, `TIMESTAMP`.
- **NULL**: "값이 없음 또는 모름"이다. 0 이나 빈 문자열과 다르다(단, 오라클은 빈 문자열을 NULL 로 취급한다). 비교는 `IS NULL` 로 한다(`= NULL` 은 참이 되지 않는다).
- **DEFAULT**: 값을 주지 않고 삽입할 때 들어갈 값이다.
- 이름 규칙과 표준 용어는 데이터 사전·표준화 규칙(용어 사전)을 따른다.
