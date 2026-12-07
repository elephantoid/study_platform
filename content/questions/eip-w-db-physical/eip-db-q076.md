---
id: eip-db-q076
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.5.3
choices:
- 쿠폰 데이터를 생성하는 프로세스가 빠졌을 가능성이 있다
- 쿠폰 데이터는 아무도 조회하지 않는다
- 쿠폰 테이블에 인덱스가 너무 많다
- 쿠폰 엔터티는 정규화가 끝났다
answerIndex: 0
reviewTarget:
  cardId: eip-db-c046
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

CRUD 매트릭스를 검토하다 '쿠폰' 엔터티의 열에 C 가 하나도 없음을 발견했다. 무엇을 뜻하는가?

## 해설

정답: ①

- ① 정답. 모든 엔터티는 누군가 생성(C)해야 한다.
- ② 조회 여부는 R 표시로 판단한다.
- ③ CRUD 매트릭스로 인덱스 개수를 알 수 없다.
- ④ 정규화 상태와는 관계없다.
