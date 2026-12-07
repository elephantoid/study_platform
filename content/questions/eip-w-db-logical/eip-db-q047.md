---
id: eip-db-q047
topicId: eip-w-db-logical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.3
choices:
- 부서 테이블에 사원번호를 둔다
- 사원 테이블에 부서의 기본키를 둔다
- 반드시 별도의 관계 테이블을 만든다
- 외래키 없이 두 테이블 이름을 같게 한다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c025
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

부서(1)와 사원(N) 관계를 관계형 테이블로 바꿀 때 외래키를 두는 곳은?

## 해설

정답: ②

- ① 부서 한 곳에 사원이 여럿이므로 부서 쪽에 둘 수 없다.
- ② 정답. 1:N 관계는 N 쪽에 1 쪽의 기본키를 외래키로 둔다.
- ③ 별도 테이블은 M:N 관계에 필요하다. 1:N 에는 쓰지 않아도 된다.
- ④ 이름으로는 관계를 표현할 수 없다.
