---
id: eip-db-q046
topicId: eip-w-db-logical
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.3.2.3
choices:
- 학생 테이블에 과목코드 외래키를 하나 둔다
- 과목 테이블에 학번 외래키를 하나 둔다
- 학번과 과목코드를 외래키로 갖는 수강 테이블을 따로 만든다
- 두 테이블을 하나로 합친다
answerIndex: 2
reviewTarget:
  cardId: eip-db-c025
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

학생과 과목 사이의 수강 관계가 M:N 일 때 관계형 스키마로 바꾸는 방법으로 알맞은 것은?

## 해설

정답: ③

- ① 학생 한 명이 여러 과목을 들으므로 외래키 하나로는 표현할 수 없다.
- ② 한 과목을 여러 학생이 들으므로 외래키 하나로는 표현할 수 없다.
- ③ 정답. M:N 은 교차(관계) 테이블로 분해한다. 보통 두 외래키를 합쳐 기본키로 쓴다.
- ④ 중복과 이상이 생긴다.
