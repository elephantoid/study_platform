---
id: eip-pl-q040
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.3
choices:
- '7'
- '10.25'
- '6'
- '13'
answerIndex: 0
reviewTarget:
  cardId: eip-pl-c020
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 작업이 시각 0에 모두 도착했다. SJF 스케줄링의 평균 대기 시간은?

| 작업 | 실행 시간 |
|---|---|
| P1 | 6 |
| P2 | 8 |
| P3 | 7 |
| P4 | 3 |

## 해설

정답: ①

- ① 정답. 실행 순서 P4(3) → P1(6) → P3(7) → P2(8), 대기 시간 0, 3, 9, 16 → 평균 28 ÷ 4 = 7.
- ② 동시 도착의 순서를 표 순서(P1→P2→P3→P4)로 처리한 FCFS 의 평균 대기 시간이다(0, 6, 14, 21).
- ③ 계산 실수다.
- ④ 평균 반환 시간(3, 9, 16, 24 → 52 ÷ 4)이다.
