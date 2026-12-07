---
id: eip-db-q065
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.4
choices:
- 인덱스를 블록 안에 함께 저장하기 위해
- 기존 행이 UPDATE 로 길어질 때 같은 블록에 머물게 하기 위해
- 삭제된 행을 휴지통처럼 보관하기 위해
- 암호화 키를 저장하기 위해
answerIndex: 1
reviewTarget:
  cardId: eip-db-c037
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

블록 안에 비워 두는 공간 비율(PCTFREE)을 정하는 주된 이유는?

## 해설

정답: ②

- ① 인덱스는 별도 세그먼트에 저장한다.
- ② 정답. 여유 공간이 없으면 행이 다른 블록으로 옮겨져(행 이주) I/O 가 늘어난다.
- ③ 삭제 공간 관리와는 별개다.
- ④ 키는 블록 여유 공간에 두지 않는다.
