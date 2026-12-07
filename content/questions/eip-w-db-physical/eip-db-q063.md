---
id: eip-db-q063
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.3
choices:
- 일요일 전체 백업만
- 일요일 전체 + 수요일 증분
- 일요일 전체 + 월·화·수 증분 모두
- 수요일 증분만
answerIndex: 2
reviewTarget:
  cardId: eip-db-c036
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

일요일에 전체 백업, 월·화·수요일에 매일 증분 백업을 했다. 목요일에 장애가 났을 때 수요일 증분 백업 시점으로 복구하려면 필요한 백업은?

## 해설

정답: ③

- ① 월~수 변경이 빠진다.
- ② 수요일 증분은 화요일 이후 변경만 담으므로 월·화 변경이 빠진다.
- ③ 정답. 증분 백업은 전체 백업 위에 모든 증분을 순서대로 적용해야 한다.
- ④ 기준이 되는 전체 백업이 없다.

같은 상황에서 차등 백업을 했다면 일요일 전체 + 수요일 차등 두 개로 충분하다.
