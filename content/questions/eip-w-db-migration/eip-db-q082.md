---
id: eip-db-q082
topicId: eip-w-db-migration
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.1.3
choices:
- 순차 파일
- 인덱스 순차 파일
- 직접 파일
- 로그 파일
answerIndex: 2
reviewTarget:
  cardId: eip-db-c050
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

키 값을 해시 함수로 변환해 레코드의 저장 주소를 바로 계산하는 파일 조직은?

## 해설

정답: ③

- ① 순서대로 저장하므로 특정 레코드를 찾으려면 앞부터 읽어야 한다.
- ② 인덱스를 거쳐 찾는다.
- ③ 정답. 직접(해시) 파일이다.
- ④ 파일 조직 방식이 아니다.
