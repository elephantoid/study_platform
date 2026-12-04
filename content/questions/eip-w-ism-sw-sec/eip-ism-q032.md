---
id: eip-ism-q032
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.4
choices:
- fgets()
- gets()
- snprintf()
- strncpy()
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

C 언어에서 입력 길이를 확인하지 않아 버퍼 오버플로를 일으키기 쉬워 사용을 피해야 하는 함수는?

## 해설

정답: ②

- ① 읽을 최대 길이를 지정할 수 있는 안전한 대체 함수다.
- ② 정답. 길이를 검사하지 않아 C11 에서 표준에서 제거되었다.
- ③ 출력 길이를 제한하는 함수다.
- ④ 복사 길이를 제한하는 함수다.
