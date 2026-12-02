---
id: eip-db-c037
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.2.4
reviewTarget:
  cardId: eip-db-c038
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

테이블 저장 사이징(용량 산정)은 어떻게 하는가?

## 해설

**테이블 저장 사이징**은 테이블과 인덱스가 차지할 공간을 미리 계산해 테이블스페이스와 스토리지를 할당하는 일이다.

1. **행 길이** = 열마다 평균 길이의 합 + 행 헤더·열 헤더 오버헤드
2. **블록당 행 수** = (블록 크기 − 블록 헤더 − PCTFREE 로 비워 둘 공간) ÷ 행 길이, 소수점 **내림**(오라클의 PCTFREE 는 블록 전체에 대한 비율이다)
   - **PCTFREE**: 블록 안에 나중 UPDATE 로 행이 길어질 때를 위해 비워 둘 비율이다. 너무 작으면 행 이주(row migration)가 생기고, 너무 크면 공간이 낭비된다.
3. **필요 블록 수** = 예상 행 수 ÷ 블록당 행 수, 소수점 **올림**
4. **초기 용량과 증가분**: 초기 데이터 건수, 일·월 증가 건수, 보존 기간을 반영한다.

인덱스, 임시 공간, 로그, 백업, 여유율(보통 20~30%)도 따로 산정한다. 테이블스페이스는 업무별·용도별(데이터와 인덱스 분리, 크기·변경 빈도 차이)로 나누는 것이 관리와 I/O 분산에 좋다.
