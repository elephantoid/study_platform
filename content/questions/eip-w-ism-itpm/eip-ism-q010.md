---
id: eip-ism-q010
topicId: eip-w-ism-itpm
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.3.2
choices:
- RAID 0
- RAID 1
- RAID 5
- RAID 6
answerIndex: 2
reviewTarget:
  cardId: eip-ism-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

스트라이핑에 분산 패리티를 더해 디스크 한 개가 고장 나도 데이터를 복구할 수 있고, 최소 3개의 디스크가 필요한 RAID 레벨은?

## 해설

정답: ③

- ① 스트라이핑만 쓰고 패리티·미러링 같은 중복 저장이 없어 디스크 하나가 고장 나면 데이터를 잃는다.
- ② 미러링 방식이다.
- ③ 정답.
- ④ 이중 패리티라 디스크 두 개 고장까지 견디며 최소 4개가 필요하다.
