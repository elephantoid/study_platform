---
id: eip-pl-c015
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.3.2
reviewTarget:
  cardId: eip-pl-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

언어별 데이터 입출력(C 의 printf·scanf 형식 지정자, Java·Python 의 입출력)은 어떻게 하는가?

## 해설

**C 형식 지정자 (printf 출력)**

| 지정자 | 출력 | 예 |
|---|---|---|
| %d | 10진 정수 | 42 |
| %o / %x | 8진 / 16진 정수 | 52 / 2a |
| %f | 실수(기본 소수 6자리) | 3.140000 |
| %c | 문자 1개 | A |
| %s | 문자열 | hello |
| %5d / %-5d | 폭 5, 오른쪽 / 왼쪽 정렬 | "   42" / "42   " |
| %.2f | 소수 둘째 자리까지(반올림) | 3.14 |

- `scanf("%d", &n);` 처럼 입력은 변수의 **주소**를 넘긴다. 문자 배열은 `scanf("%19s", buf);` 처럼 쓴다(인자로 쓰인 배열 이름은 첫 원소의 주소로 변환된다). `scanf` 에서 `%f` 는 `float *`, `%lf` 는 `double *` 를 받는다.
- **Java**: `System.out.println()`(줄바꿈), `print()`, `printf()`. 입력은 `Scanner sc = new Scanner(System.in);`.
- **Python**: `print(a, b, sep=",", end="")`. 기본 구분자는 공백, 기본 끝은 줄바꿈. 입력은 `input()`(항상 문자열을 돌려준다).
- 파일 입출력: C `fopen/fprintf/fclose`, Python `with open(...) as f:`.
