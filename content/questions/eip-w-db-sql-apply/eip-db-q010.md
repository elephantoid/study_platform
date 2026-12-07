---
id: eip-db-q010
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.2
choices:
- B 의 권한만 회수되고 C 는 그대로 가진다
- B 와 C 의 권한이 모두 회수된다
- C 의 권한만 회수된다
- 재부여된 권한이 있으면 회수할 수 없어 오류가 난다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

A 가 B 에게 `WITH GRANT OPTION` 으로 권한을 주었고, B 는 그 권한을 C 에게 주었다. B 는 A 에게서만, C 는 B 에게서만 이 권한을 받았고, 역할 등으로 같은 권한을 따로 가진 사람은 없다. A 가 B 에게서 그 권한을 `CASCADE` 로 회수하면 어떻게 되는가?

## 해설

정답: ②

- ① 이것은 연쇄 회수를 하지 않는 경우의 설명이다. CASCADE 는 연쇄 회수다.
- ② 정답. CASCADE 는 B 가 재부여한 C 의 권한까지 함께 회수한다.
- ③ 직접 회수 대상인 B 의 권한도 사라진다.
- ④ 오류가 나는 것은 `RESTRICT` 로 회수할 때다(재부여된 권한이 있으면 거부한다).
