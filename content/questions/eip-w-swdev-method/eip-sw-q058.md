---
id: eip-sw-q058
topicId: eip-w-swdev-method
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.5.1.4
choices:
- 3,500
- 4,000
- 4,500
- 13,500
answerIndex: 1
reviewTarget:
  cardId: eip-sw-c032
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

어떤 모듈의 코드 라인 수를 낙관치 2,000, 중간치 3,500, 비관치 8,000 으로 추정했다. LOC 기법의 예측치는?

## 해설

정답: ②

- ① 중간치를 그대로 쓴 값이다.
- ② 정답. (2,000 + 4 × 3,500 + 8,000) ÷ 6 = 24,000 ÷ 6 = 4,000.
- ③ 세 값의 단순 평균(13,500 ÷ 3)이다.
- ④ 세 값을 더하기만 한 값이다.
