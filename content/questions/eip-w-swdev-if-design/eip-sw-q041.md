---
id: eip-sw-q041
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.3.5
choices:
- Point-to-Point
- Hub & Spoke
- Message Bus
- Hybrid
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c028
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

EAI 구축 유형 중 중앙의 허브를 거쳐 데이터를 주고받으며, 확장·관리가 쉽지만 허브에 장애가 나면 전체에 영향을 주는 유형은?

## 해설

정답: ②

- ① 중앙 허브 없이 1:1 로 직접 연결한다.
- ② 정답.
- ③ 미들웨어 버스를 두는 유형이다.
- ④ 그룹 안은 허브, 그룹 사이는 버스를 쓰는 혼합형이다.
