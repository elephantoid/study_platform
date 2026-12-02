---
id: eip-db-q075
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.5.2
choices:
- 엔터티 → 테이블
- 속성 → 칼럼
- 관계 → 외래키 제약
- 식별자 → 인덱스 정의서에서 삭제
answerIndex: 3
reviewTarget:
  cardId: eip-db-c045
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

논리 ERD 의 요소가 물리 ERD 로 바뀌는 대응으로 옳지 않은 것은?

## 해설

정답: ④

- ① 옳다.
- ② 옳다.
- ③ 옳다.
- ④ 틀리다. 주식별자는 기본키(PK)가 되고, 보조 식별자는 UNIQUE 제약으로 남긴다.
