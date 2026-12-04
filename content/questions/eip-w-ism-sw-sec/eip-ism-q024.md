---
id: eip-ism-q024
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.4
choices:
- 에러 처리
- 캡슐화
- API 오용
- 시간 및 상태
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c013
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

웹 페이지에 데이터베이스 오류의 SQL 문과 스택 트레이스가 그대로 표시되었다. 어떤 영역의 보안 약점인가?

## 해설

정답: ①

- ① 정답. 오류 메시지를 통한 정보 노출이다.
- ② 데이터·기능을 부적절하게 노출하는 약점 영역이다. 오류 메시지 노출은 에러 처리 영역으로 분류한다.
- ③ 보안에 취약한 API 를 쓰는 약점 영역이다.
- ④ 동시 실행·자원 사용 시점에 관한 약점 영역이다.
