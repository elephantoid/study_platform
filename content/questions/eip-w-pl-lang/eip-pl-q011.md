---
id: eip-pl-q011
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.1
choices:
- -3 -1
- -4 1
- -3 1
- -4 -1
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 Python 코드의 출력은?

```python
print(-7 // 2, -7 % 2)
```

## 해설

정답: ②

- ① C·Java 의 결과(0 방향 버림)다.
- ② 정답. Python 의 // 는 음의 무한대 방향으로 내리므로 -4, 나머지는 제수(2)의 부호를 따라 1 이다.
- ③ 몫과 나머지가 서로 맞지 않는다(-3 × 2 + 1 = -5).
- ④ 나머지 부호가 다르다. Python 은 제수의 부호를 따른다.
