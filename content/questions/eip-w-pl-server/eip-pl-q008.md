---
id: eip-pl-q008
topicId: eip-w-pl-server
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.3.1
choices:
- 매일 1시 30분
- 매주 월요일 1시 30분
- 매월 1일 1시 30분
- 매주 월요일 30시 1분
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c005
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

리눅스 cron 표현식 `30 1 * * 1` 의 실행 시점은?

## 해설

정답: ②

- ① 요일 칸이 1(월요일)로 지정되어 있다.
- ② 정답. 필드 순서는 분(30) 시(1) 일(*) 월(*) 요일(1 = 월요일)이다.
- ③ 일(셋째 칸)은 * 이다.
- ④ 분과 시의 순서를 바꿨다. 시는 0–23 이다.
