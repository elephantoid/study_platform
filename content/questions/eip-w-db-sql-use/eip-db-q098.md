---
id: eip-db-q098
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.1.1
choices:
- ALTER TABLE
- UPDATE
- GRANT
- INSERT
answerIndex: 0
reviewTarget:
  cardId: eip-db-c010
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

기존 테이블에 새 열을 추가하거나 열의 정의를 변경하는 데 사용하는 DDL 명령은?

## 해설

정답: ①

- ① 정답. ALTER TABLE은 테이블의 열이나 제약 조건 등 구조를 변경하는 DDL 명령이다.
- ② UPDATE는 테이블에 저장된 행의 값을 변경하는 DML 명령이다.
- ③ GRANT는 사용자에게 권한을 부여하는 DCL 명령이다.
- ④ INSERT는 테이블에 행을 추가하는 DML 명령이다.
