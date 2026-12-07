---
id: eip-pl-q022
topicId: eip-w-pl-lang
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.2.2
choices:
- 멍멍...
- 멍......
- '......'
- 멍
answerIndex: 1
reviewTarget:
  cardId: eip-pl-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

다음 Python 코드의 출력은?

```python
class Animal:
    def sound(self):
        return "..."

class Dog(Animal):
    def sound(self):
        return "멍"

class Cat(Animal):
    pass

print("".join(a.sound() for a in [Dog(), Cat(), Animal()]))
```

## 해설

정답: ②

- ① Cat 은 sound 를 재정의하지 않았으므로 "멍" 이 아니라 상위의 "..." 를 쓴다.
- ② 정답. Dog 는 재정의한 "멍", Cat 과 Animal 은 Animal 의 "..." 를 돌려준다.
- ③ Dog 의 재정의(오버라이딩)를 반영하지 않았다.
- ④ 세 객체 모두 호출된다.
