---
id: eip-db-c015
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.1
reviewTarget:
  cardId: eip-db-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

뷰(view)는 무엇이며 장단점과 제약은 무엇인가?

## 해설

**뷰**는 하나 이상의 테이블에서 유도한 **가상 테이블**이다. 정의(SELECT 문)만 저장하고, 조회할 때 기본 테이블에서 계산한다.

```sql
CREATE VIEW 우수학생 AS SELECT 학번, 이름 FROM 학생 WHERE 평점 >= 4.0;
```

- **장점**: 복잡한 질의를 단순화한다. 필요한 열·행만 보여 줘 **보안**(접근 제어)을 높인다. 기본 테이블 구조가 바뀌어도 응용을 덜 고치게 해 **논리적 독립성**을 준다. 같은 데이터를 사용자마다 다르게 보여 줄 수 있다.
- **단점·제약**: 표준 SQL 에는 뷰 정의를 바꾸는 `ALTER VIEW` 가 없어 보통 `DROP` 후 다시 만든다(MySQL 의 `ALTER VIEW`·`CREATE OR REPLACE VIEW`, SQL Server 의 `ALTER VIEW`·`CREATE OR ALTER VIEW` 처럼 확장으로 지원하는 DBMS 도 있다). 일반 뷰에는 인덱스를 만들 수 없다(구체화된 뷰·SQL Server 의 인덱싱된 뷰는 예외). 집계·DISTINCT·GROUP BY·조인을 포함한 뷰는 갱신(INSERT·UPDATE·DELETE)에 제약이 있다.
- 기본 테이블을 지우면 그 테이블로 정의한 뷰도 쓸 수 없다(`DROP … CASCADE` 면 함께 삭제).
- 물리적으로 결과를 저장하는 **구체화된 뷰(materialized view)** 는 별개 개념이다.
