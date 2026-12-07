---
id: eip-db-c017
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.3
reviewTarget:
  cardId: eip-db-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

집합 연산자 UNION·UNION ALL·INTERSECT·EXCEPT(MINUS)는 어떻게 동작하는가?

## 해설

집합 연산자는 **두 SELECT 결과**를 하나로 합친다. 두 결과의 **열 개수가 같고 대응하는 열의 타입이 호환**되어야 한다. 결과의 열 이름은 첫 번째 SELECT 를 따르고, ORDER BY 는 맨 끝에 한 번만 쓴다.

| 연산자 | 결과 | 중복 |
|---|---|---|
| UNION | 합집합 | 제거한다(정렬이나 해시 비용이 든다) |
| UNION ALL | 합집합 | **남긴다**(가장 빠르다) |
| INTERSECT | 교집합 | 제거한다 |
| EXCEPT (오라클 MINUS) | 차집합(앞 결과에서 뒤 결과를 뺌) | 제거한다 |

결과에 중복 행이 나올 수 없다고 확실하거나 중복을 남겨도 되면 UNION 대신 UNION ALL 을 써서 중복 제거 비용을 아낀다. (두 결과 사이에 겹침이 없어도 한쪽 결과 안에 중복이 있으면 둘의 결과는 다르다.)
