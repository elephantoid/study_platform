---
id: eip-pl-c010
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.2.1
reviewTarget:
  cardId: eip-pl-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

절차적 프로그래밍 언어의 특징과 대표 언어는 무엇인가?

## 해설

**절차적 프로그래밍**은 프로그램을 **순서대로 실행되는 명령과 함수(프로시저)의 호출**로 구성한다. 데이터와 처리를 분리하고, 큰 문제를 작은 함수로 나눠(하향식 설계) 해결한다.

- **특징**: 순차·선택·반복 구조로 흐름을 기술한다. 함수 재사용으로 중복을 줄인다. 컴퓨터의 명령 실행 방식과 구조가 비슷하다.
- **단점**: 데이터가 여러 함수에 흩어져 규모가 커지면 유지보수가 어렵다. 데이터 보호(캡슐화)가 약하다.
- **대표 언어**: C, FORTRAN, COBOL, Pascal, BASIC, ALGOL.
  - FORTRAN: 과학·공학 계산용으로 개발되어 널리 보급된 초기 고급 언어
  - COBOL: 사무 처리용
  - C: 시스템 프로그래밍(유닉스), 포인터로 메모리 직접 제어
