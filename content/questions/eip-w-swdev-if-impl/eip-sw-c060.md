---
id: eip-sw-c060
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.1.2
reviewTarget:
  cardId: eip-sw-c061
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 데이터 표준 확인은 어떻게 하는가?

## 해설

**데이터 표준 확인**은 연계되는 송수신 시스템의 데이터가 **서로 맞는 형식과 의미**를 갖는지 확인하고, 인터페이스에 쓸 표준을 정하는 일이다.

**절차**
1. 데이터 인터페이스 확인: 송수신 시스템의 데이터 항목, 타입, 길이, 코드 체계를 확인한다.
2. 인터페이스 기능별 데이터 항목 확인: 기능마다 필요한 항목을 정리한다.
3. 기능별 항목과 표준 후보를 대조해 추가·수정·삭제할 항목을 정하고, 항목의 출처와 매핑(코드 변환) 규칙을 기록한다.
4. 종합 검토 후 최종 인터페이스 데이터 표준을 확정한다.

**확인 항목**: 항목명과 의미, 데이터 타입·길이 일치, 필수 여부, 코드 값 매핑(예: 송신 '1/2' ↔ 수신 'M/F'), 날짜·숫자 형식, 문자 인코딩(UTF-8 등), NULL 처리.

결과물은 인터페이스 데이터 표준(항목 정의서 + 코드 매핑표)이고, 이후 인터페이스 명세서와 구현의 기준이 된다.
