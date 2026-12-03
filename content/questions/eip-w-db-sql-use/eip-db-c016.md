---
id: eip-db-c016
topicId: eip-w-db-sql-use
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.2
reviewTarget:
  cardId: eip-db-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

인덱스는 왜 빠르며, 언제 만들고 언제 피해야 하는가?

## 해설

**인덱스**는 키 값과 그 행을 찾아갈 정보(ROWID, InnoDB 보조 인덱스는 기본키 값)를 담은 별도 구조다. 대부분 키 순서로 정렬한 **B+트리**라서 전체 테이블을 읽지 않고 로그 시간에 찾는다.

- **종류**: B+트리(범위 검색에 강함), 비트맵(값의 종류가 적은 열, 분석용), 해시(같은지 비교만), 함수 기반 인덱스, 클러스터드 인덱스(테이블 행을 인덱스 순서로 저장, 테이블당 하나).
- **만들 때**: 조인 키, WHERE 조건에 자주 쓰이고 선택도가 좋은 열(조건에 맞아 선택되는 행이 전체의 일부뿐인 열), ORDER BY 열.
- **피할 때**: 행 수가 적은 테이블, 값의 종류가 적은 열(성별 등, B+트리 기준), 갱신이 잦은 테이블(INSERT·UPDATE·DELETE 마다 인덱스도 고쳐야 한다).
- **일반 인덱스를 쓰기 어려운 조건**(함수 기반·부분 인덱스로 피할 수 있는 경우도 있다): 열을 가공한 조건(`WHERE SUBSTR(이름,1,1)='김'`), 앞이 `%` 인 LIKE(`'%김'`), 암시적 형 변환, 부정 조건(`<>`) 등.
- 문법: `CREATE [UNIQUE] INDEX 이름 ON 테이블(열 …);`, `DROP INDEX 이름;`
