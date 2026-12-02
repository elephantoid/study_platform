---
id: eip-db-q018
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.1
choices:
- ON DELETE RESTRICT
- ON DELETE SET NULL
- ON DELETE CASCADE
- ON UPDATE NO ACTION
answerIndex: 2
reviewTarget:
  cardId: eip-db-c010
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

학과 테이블의 행을 지울 때 그 학과를 참조하는 학생 행도 함께 지워지도록 하는 외래키 옵션은?

## 해설

정답: ③

- ① 참조하는 자식이 있으면 부모 삭제를 거부한다.
- ② 자식의 외래키 값을 NULL 로 바꾸고 자식 행은 남긴다.
- ③ 정답. 부모 삭제가 자식 행 삭제로 이어진다.
- ④ 갱신 시의 동작이고, 거부에 해당한다.
