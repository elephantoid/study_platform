---
id: eip-pl-q030
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.2
choices:
- A B C!D
- A-B-C!D
- 'A-B-C!

  D'
- ABC-!D
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 Python 코드의 출력은?

```python
print("A", "B", "C", sep="-", end="!")
print("D")
```

## 해설

정답: ②

- ① sep 을 "-" 로 바꿨으므로 공백이 아니다.
- ② 정답. 구분자는 "-", 끝은 줄바꿈 대신 "!" 이므로 다음 출력 D 가 같은 줄에 이어진다.
- ③ end 를 "!" 로 바꿨으므로 줄바꿈이 없다.
- ④ sep 은 값 사이에 들어간다.
