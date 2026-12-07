---
id: eip-db-c009
topicId: eip-w-db-sql-apply
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.1.2.5
reviewTarget:
  cardId: eip-db-c001
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

절차형 SQL 의 오류 처리(예외 처리)는 어떻게 하는가?

## 해설

실행 중 오류가 나면 제어가 **예외 처리부**로 넘어가 미리 정한 처리를 한다. 처리하지 않은 예외는 호출자에게 전달되고, 그 블록의 작업은 실패한다.

- **PL/SQL**: `EXCEPTION WHEN NO_DATA_FOUND THEN … WHEN TOO_MANY_ROWS THEN … WHEN OTHERS THEN …`.
  - `NO_DATA_FOUND`: `SELECT … INTO` 의 결과가 0행일 때
  - `TOO_MANY_ROWS`: `SELECT … INTO` 의 결과가 2행 이상일 때
  - `ZERO_DIVIDE`, `DUP_VAL_ON_INDEX`(유일 인덱스 중복) 등
  - 사용자 정의 예외는 `RAISE` 로 직접 발생시킨다.
- **MySQL**: `DECLARE CONTINUE|EXIT HANDLER FOR SQLEXCEPTION …`. CONTINUE 는 처리 후 다음 문장을 계속 실행하고, EXIT 는 블록을 끝낸다.
- 예외가 났다고 이전 변경이 자동으로 취소되지는 않는다. 필요하면 `ROLLBACK`(또는 저장점까지 `ROLLBACK TO`)으로 되돌리고, 오류를 로그에 남긴 뒤 `RAISE` 로 호출자에게 알리는 것이 기본 패턴이다.
- `WHEN OTHERS` 로 모든 예외를 삼키고 아무것도 하지 않는 처리는 원인을 숨기므로 피한다.
