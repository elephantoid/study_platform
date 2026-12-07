---
id: eip-pl-q031
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.3
choices:
- ABE
- ACE
- ACDE
- ABDE
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 Python 코드의 출력은?

```python
out = []
try:
    out.append("A")
    x = [1, 2, 3][5]
    out.append("B")
except IndexError:
    out.append("C")
else:
    out.append("D")
finally:
    out.append("E")
print("".join(out))
```

## 해설

정답: ②

- ① 예외가 난 뒤의 "B" 는 실행되지 않는다.
- ② 정답. A 추가 → 인덱스 예외 → except 의 C → finally 의 E.
- ③ else 는 예외가 없을 때만 실행된다.
- ④ 예외가 났으므로 B 와 D 는 실행되지 않는다.
