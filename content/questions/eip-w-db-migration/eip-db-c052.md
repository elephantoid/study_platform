---
id: eip-db-c052
topicId: eip-w-db-migration
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.2.2
reviewTarget:
  cardId: eip-db-c053
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터 전환 체크리스트는 단계별로 무엇을 확인하는가?

## 해설

**체크리스트**는 전환 작업의 각 단계에서 빠뜨리기 쉬운 항목을 점검표로 만든 것이다. 담당자·완료 여부·확인 시각을 함께 기록한다.

- **전환 전**: 원천·목표 백업 완료, 원천 데이터 변경 동결, 전환 프로그램 최종 버전 확인, (일괄 전환이면) 목표 테이블 초기화, 제약조건·인덱스·트리거 비활성화 여부(적재 속도를 위해), 디스크 공간, 원복 절차 준비
- **전환 중**: 단계별 시작·종료 시각, 처리 건수, 오류 건수와 로그, 예정 시간 대비 진행률
- **전환 후**: 비활성화했던 제약조건·트리거의 재활성화와 기존 행 검증, 인덱스 재생성, 통계 수집, 건수·합계 대조, 업무 담당자 검증, 오류 데이터 처리 결과, 원복 여부 최종 판단(Go/No-Go)

체크리스트는 모의 전환 결과로 계속 보완한다.
