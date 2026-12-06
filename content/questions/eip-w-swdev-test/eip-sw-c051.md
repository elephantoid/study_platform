---
id: eip-sw-c051
topicId: eip-w-swdev-test
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.1.3
reviewTarget:
  cardId: eip-sw-c052
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

테스트 시나리오는 무엇이며 테스트 케이스와 어떻게 다른가?

## 해설

**테스트 시나리오**는 테스트 케이스들을 **실제 업무 흐름 순서대로 묶은 동작 절차**다. 테스트 케이스가 특정 목적을 위한 입력·실행 조건·기대 결과의 명세라면, 시나리오는 "사용자가 로그인 → 상품 검색 → 장바구니 → 결제" 같은 **흐름 전체**를 검사한다.

**작성 시 유의 사항**
- 시스템별·모듈별·항목별로 **분리해** 작성한다.
- 고객 요구사항과 설계 문서를 바탕으로 작성한다.
- 각 시나리오에 테스트 항목을 하나의 이벤트로 적되, 유스케이스 사이의 업무 흐름이 정상인지도 확인할 수 있게 한다.
- 개발된 모듈·프로그램의 연계가 정상인지 검증할 수 있도록 한다.

구성 예: 시나리오 ID, 업무 흐름, 사전 조건, 단계별 테스트 케이스 목록, 기대 결과, 테스트 데이터.
