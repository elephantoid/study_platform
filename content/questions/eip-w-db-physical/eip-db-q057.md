---
id: eip-db-q057
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.4
choices:
- API 방식
- 플러그인 방식
- TDE 방식
- 해시 방식
answerIndex: 2
reviewTarget:
  cardId: eip-db-c032
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

응용 프로그램과 SQL 을 고치지 않고 DBMS 가 저장 시점에 데이터 파일을 자동으로 암호화하는 방식은?

## 해설

정답: ③

- ① 응용에서 암호화 함수를 호출해야 하므로 응용을 고쳐야 한다.
- ② DB 서버의 암호화 함수를 쓰도록 SQL 이나 뷰를 손봐야 하는 경우가 많다.
- ③ 정답. TDE(Transparent Data Encryption)다.
- ④ 해시는 알고리즘의 종류이지 적용 방식이 아니다.
