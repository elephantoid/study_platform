---
id: eip-sw-c062
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.2.2
reviewTarget:
  cardId: eip-sw-c063
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

소프트웨어 연계 테스트는 어떻게 하며 무엇을 확인하는가?

## 해설

**연계 테스트**는 구성 요소(송신 시스템, 연계 솔루션, 수신 시스템)가 **함께 정상 동작하는지** 확인하는 테스트다.

**절차**: 연계 테스트 케이스 작성 → 연계 테스트 환경 구축 → 연계 테스트 수행 → 연계 테스트 수행 결과 검증.

**테스트 구분**
- **송수신 연계 응용 프로그램 테스트**: 송신 측의 데이터 생성·전송, 수신 측의 데이터 반영 기능을 각각 단위로 검사.
- **연계 테스트(통합)**: 송신부터 수신까지 전체 흐름(데이터 건수·내용 일치, 오류 처리, 재처리, 응답 시간)을 검사.

**확인 항목**: 송신·수신·반영 건수와 데이터 내용이 명세와 테스트 케이스의 기대 결과와 일치하는가(1:1 연계라면 송신 건수 = 수신 건수), 코드 변환이 맞는가, 오류 시 로그·알림·재처리가 되는가, 보안(암호화) 적용, 성능(처리 시간).
검증 도구: xUnit, STAF(데몬으로 분산 테스트), FitNesse, NTAF, Selenium, watir.
