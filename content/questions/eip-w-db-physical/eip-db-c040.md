---
id: eip-db-c040
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.3.2
reviewTarget:
  cardId: eip-db-c041
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

물리 모델에서 칼럼 속성(타입·길이·NULL·기본값·제약)은 어떤 기준으로 정하는가?

## 해설

논리 모델의 속성을 물리 칼럼으로 바꿀 때는 DBMS 에 맞춰 다음을 정한다.

- **데이터 타입과 길이**: 도메인 정의를 따른다. 같은 의미의 칼럼은 테이블이 달라도 **같은 타입·길이**로 맞춘다. 타입이 서로 다르면 조인할 때 암시적 형 변환이 생겨 변환되는 쪽 열의 인덱스를 못 쓰거나 변환 오류가 날 수 있다.
  - 가변 문자는 `VARCHAR`, 고정 코드는 `CHAR`, 금액은 오차 없는 `DECIMAL`, 날짜는 날짜 타입을 쓴다(문자열 날짜는 피한다).
- **NULL 허용**: 필수 값은 `NOT NULL`. NULL 이 많으면 집계·비교에서 실수가 생기므로 꼭 필요한 곳만 허용한다.
- **기본값(DEFAULT)**: 입력하지 않을 때 들어갈 값(등록일 = 현재 시각 등).
- **CHECK 제약**: 허용 범위(성별 IN ('M','F')).
- **칼럼 순서**: 고정 길이·NOT NULL 칼럼을 앞에, NULL 이 많은 가변 칼럼을 뒤에 두면 저장 공간이 줄어드는 DBMS 가 있다.
