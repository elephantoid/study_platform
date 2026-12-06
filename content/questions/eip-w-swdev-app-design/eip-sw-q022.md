---
id: eip-sw-q022
topicId: eip-w-swdev-app-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.3.1.2
choices:
- 계층형 패턴
- 파이프-필터 패턴
- 브로커 패턴
- 마스터-슬레이브 패턴
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c013
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 스트림을 처리하는 단계를 여러 필터로 나누고 필터 사이를 파이프로 연결해, 필터를 재사용·교체하기 쉬운 아키텍처 패턴은?

## 해설

정답: ②

- ① 계층 사이 서비스 제공 구조다.
- ② 정답. 유닉스 셸의 `|` 가 대표 예다.
- ③ 중개자가 요청을 알맞은 서버에 연결한다.
- ④ 마스터가 작업을 나눠 슬레이브에 맡긴다.
