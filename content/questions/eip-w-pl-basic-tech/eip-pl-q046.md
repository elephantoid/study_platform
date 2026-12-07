---
id: eip-pl-q046
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.5
choices:
- chmod 754 file
- chmod 745 file
- chmod 644 file
- chmod 777 file
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c022
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

파일의 권한을 소유자는 읽기·쓰기·실행, 그룹은 읽기·실행, 기타 사용자는 읽기만 허용하도록 바꾸는 명령은?

## 해설

정답: ①

- ① 정답. rwx = 4+2+1 = 7, r-x = 4+1 = 5, r-- = 4.
- ② 그룹과 기타의 값을 바꿨다.
- ③ 소유자 rw-, 그룹·기타 r-- 이다.
- ④ 모두에게 모든 권한을 준다.
