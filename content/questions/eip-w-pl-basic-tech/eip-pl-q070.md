---
id: eip-pl-q070
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.2.2
choices:
- 데이터 링크 계층
- 응용 계층
- 물리 계층
- 전송 계층
answerIndex: 2
reviewTarget:
  cardId: eip-pl-c024
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '2차 재검수: Gemini 1차 지적 반영본 확인 (Gemini 주간 한도로 코디네이터 결정에 따라 Sonnet)'
  at: '2026-12-17'
---

## 문제

OSI 참조 모델에서 장치 간 비트 전송을 위해 전압, 신호 변환, 케이블·커넥터 규격 같은 전기적·기계적 특성을 정의하는 계층은?

## 해설

정답: ③

- ① 데이터 링크 계층은 인접 노드 간 프레임 전송과 오류 검출 등을 다룬다.
- ② 응용 계층은 네트워크 서비스를 응용 프로그램에 제공한다.
- ③ 정답. 물리 계층은 비트 전송에 필요한 신호, 매체, 커넥터 등의 물리적 특성을 다룬다.
- ④ 전송 계층은 종단 간 데이터 전달과 흐름 제어 등을 담당한다.
