---
id: eip-db-c018
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.4
reviewTarget:
  cardId: eip-db-c019
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

조인의 종류(내부·외부·교차·자연·셀프·세타 조인)는 어떻게 다른가?

## 해설

**조인**은 두 테이블의 행을 조건에 따라 이어 붙인다.

- **내부 조인(INNER JOIN)**: 조건을 만족하는 짝만 남긴다. 비교 연산자(=, <>, <, > 등)로 조건을 거는 조인을 **세타 조인**이라 하고, 그중 `=` 를 쓰는 것이 **동등 조인**이다.
- **자연 조인(NATURAL JOIN)**: 이름이 같은 열로 동등 조인하고, 그 열은 결과에 **한 번만** 남긴다.
- **외부 조인(OUTER JOIN)**: 짝이 없는 행도 남기고 반대편 열은 NULL 로 채운다.
  - `LEFT`: 왼쪽 테이블 행 전부 유지
  - `RIGHT`: 오른쪽 테이블 행 전부 유지
  - `FULL`: 양쪽 다 유지
- **교차 조인(CROSS JOIN)**: 조건 없이 모든 조합을 만든다. 행 수는 m × n 이다(카티션 곱).
- **셀프 조인**: 한 테이블에 별칭을 둘 붙여 자기 자신과 조인한다. 사원-관리자처럼 같은 테이블 안의 관계에 쓴다.

LEFT 외부 조인에서 오른쪽 테이블 열에 대한 일반 비교 조건(`IS NULL` 제외)을 WHERE 에 쓰면 짝 없는 행(NULL)이 걸러져 사실상 내부 조인이 된다. 짝 없는 행을 살리려면 그 조건을 ON 절에 둔다.
