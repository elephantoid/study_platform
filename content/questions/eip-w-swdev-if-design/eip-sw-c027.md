---
id: eip-sw-c027
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.3.4
reviewTarget:
  cardId: eip-sw-c028
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인터페이스 설계서(목록·상세 명세)에는 무엇을 담는가?

## 해설

**인터페이스 설계서**는 시스템 사이 인터페이스의 목록과 상세 데이터 명세를 정의한 문서다.

- **인터페이스 목록**: 인터페이스 ID, 인터페이스명, 송신·수신 시스템, 연계 방식(DB Link·EAI 등), 처리 유형(실시간·배치 등), 통신 유형(단방향·동기·비동기), 처리 주기, 데이터 형식, 관련 요구사항 ID.
- **인터페이스 명세서(상세)**: 송신 측과 수신 측의 데이터 항목(이름, 타입, 길이, 필수 여부), 매핑 규칙, 송수신 절차, 오류 처리 방안, 보안(암호화) 방식.
- **시스템 인터페이스 설계서 구성**: 시스템 인터페이스 목록 + 시스템 인터페이스 상세 설계서.
- **정적·동적 모형**: 인터페이스를 구성하는 시스템을 보여 주는 정적 모형과, 처리 흐름(시퀀스)을 보여 주는 동적 모형으로 표현하기도 한다.

설계서는 요구사항 추적 매트릭스와 연결해 모든 인터페이스 요구사항이 반영되었는지 확인한다.
