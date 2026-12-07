---
id: eip-db-c050
topicId: eip-w-db-migration
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.1.3
reviewTarget:
  cardId: eip-db-c051
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 전환에서 쓰는 파일 처리 기술(순차·인덱스 순차·직접 파일, 파일 형식)은 무엇인가?

## 해설

전환 대상 데이터는 DB 뿐 아니라 **파일**로 주고받는 경우가 많다. 파일 조직 방식과 형식을 이해해야 추출·적재 프로그램을 설계할 수 있다.

**파일 조직 방식**
- **순차 파일(Sequential)**: 레코드를 입력·키 순서대로 저장한다. 일괄 처리에 효율적이고 공간 효율이 좋다. 특정 레코드를 찾으려면 처음부터 읽어야 한다.
- **인덱스 순차 파일(ISAM)**: 순차 파일 + 인덱스. 순차 처리와 임의 접근을 모두 지원한다. 기본 구역·인덱스 구역·오버플로 구역으로 이루어진다.
- **직접(해시) 파일**: 키를 해시해 레코드 주소를 바로 계산한다. 충돌이 적으면 임의 접근이 가장 빠르고, 순차 처리에는 불리하다. 충돌이 몰리면 오버플로 영역을 더 읽어야 한다.

**전환용 파일 형식**: 고정 길이 레코드, 구분자 파일(CSV·TSV), XML·JSON. 문자 인코딩(UTF-8·EUC-KR)과 줄바꿈, 숫자·날짜 형식을 매핑 정의서에 함께 적는다.
