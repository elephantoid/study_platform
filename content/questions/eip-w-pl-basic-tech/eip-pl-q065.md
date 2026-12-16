---
id: eip-pl-q065
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.2
choices:
- 페이지와 프레임의 크기는 서로 달라 외부 단편화가 항상 발생한다.
- 페이지는 논리 메모리를 나눈 고정 크기 단위이고, 프레임은 물리 메모리를 나눈 같은 크기의 단위이다.
- 페이지는 물리 메모리 단위이고, 프레임은 논리 메모리 단위이다.
- 페이지 테이블은 각 프레임을 디스크의 파일 이름과 연결한다.
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c019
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

운영체제가 페이징 방식으로 메모리를 관리할 때, 페이지와 프레임에 대한 설명으로 옳은 것은?

## 해설

정답: ②

- ① 페이지와 프레임은 같은 크기라서 페이징에서는 외부 단편화가 생기지 않는다. 대신 마지막 페이지에서 내부 단편화가 생길 수 있다.
- ② 정답. 페이징에서는 논리 공간의 페이지와 물리 메모리의 프레임을 같은 크기로 나누어 대응시킨다.
- ③ 페이지와 프레임이 가리키는 메모리 공간이 서로 바뀌었다.
- ④ 페이지 테이블은 페이지 번호와 프레임 번호 등의 대응 정보를 관리한다.
