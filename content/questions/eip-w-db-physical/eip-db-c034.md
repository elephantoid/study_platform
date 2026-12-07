---
id: eip-db-c034
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.1
reviewTarget:
  cardId: eip-db-c035
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

파티셔닝(range·list·hash·composite)은 무엇이며 언제 이득인가?

## 해설

**파티셔닝**은 큰 테이블이나 인덱스를 논리적으로는 하나로 두고 **물리적으로 여러 조각(파티션)** 으로 나눠 저장하는 기법이다.

| 방식 | 나누는 기준 | 알맞은 데이터 |
|---|---|---|
| **범위(Range)** | 값의 구간(날짜·번호 범위) | 이력·로그처럼 기간별로 조회·삭제하는 데이터 |
| **목록(List)** | 명시한 값 목록(지역 코드 등) | 값의 종류가 정해진 데이터 |
| **해시(Hash)** | 해시 함수 결과 | 특정 기준 없이 고르게 나눠 I/O 를 분산할 데이터 |
| **조합(Composite)** | 둘을 겹침(범위-해시 등) | 큰 테이블을 두 단계로 나눌 때 |

- **이점**: 조건에 맞는 파티션만 읽어 성능이 좋아진다(파티션 프루닝). 파티션 단위로 백업·삭제·이동할 수 있어 관리가 쉽다. 파티션을 서로 다른 저장 장치에 두면 한 파티션의 장애가 다른 파티션에 미치는 영향을 줄여 가용성이 높아진다.
- **비용**: 파티션 키 설계가 잘못되면 오히려 모든 파티션을 읽는다. 관리 대상이 늘어난다.
- 비교: **수평 분할**은 행을 나누고(샤딩은 서버까지 나눈다), **수직 분할**은 열을 나눈다.
