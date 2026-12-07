---
id: eip-db-c004
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.1.4
reviewTarget:
  cardId: eip-db-c005
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

절차형 SQL(PL/SQL 계열)의 블록은 어떻게 짜여 있고, 어떤 제어 구문을 쓰는가?

## 해설

절차형 SQL 은 SQL 에 변수·조건·반복·예외 처리를 더해 **절차를 기술**한다. 오라클 PL/SQL 의 블록 구조가 표준처럼 쓰인다.

```sql
DECLARE           -- 선언부: 변수·상수·커서
  v_cnt NUMBER := 0;
BEGIN             -- 실행부: SQL 과 제어문
  SELECT COUNT(*) INTO v_cnt FROM 주문;
  IF v_cnt > 100 THEN
    UPDATE 설정 SET 상태 = 'BUSY';
  END IF;
EXCEPTION         -- 예외 처리부 (선택)
  WHEN OTHERS THEN
    ROLLBACK;   -- 이 트랜잭션의 미커밋 변경을 모두 되돌린다
    RAISE;      -- 예외를 호출자에게 다시 알린다
END;
```

- **조건문**: `IF … THEN … ELSIF … ELSE … END IF`, `CASE`
- **반복문**: `LOOP … EXIT WHEN … END LOOP`, `WHILE`, `FOR`
- **커서**: 여러 행 결과를 한 행씩 처리하는 포인터. 순서는 `DECLARE`(선언) → `OPEN` → `FETCH`(한 행씩) → `CLOSE` 다. 단일 행 `SELECT … INTO` 는 결과가 정확히 한 행일 때 쓴다(여러 행은 커서나 `BULK COLLECT INTO` 로 받는다).
- 필수 부분은 `BEGIN … END` 실행부다. 선언부와 예외 처리부는 생략할 수 있다.
