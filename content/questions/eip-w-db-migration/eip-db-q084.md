---
id: eip-db-q084
topicId: eip-w-db-migration
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.2.2
choices:
- 원천 데이터 변경 동결 시작
- 적재 전에 비활성화한 제약조건·트리거의 재활성화와 검증, 인덱스 재생성, 통계 정보 수집
- 전환 대상 범위 정의
- 매핑 정의서 초안 작성
answerIndex: 1
reviewTarget:
  cardId: eip-db-c052
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

원천 데이터를 동결하고 일괄 전환했다. 대량 적재가 끝난 직후의 체크리스트 항목으로 가장 알맞은 것은?

## 해설

정답: ②

- ① 전환 전에 할 일이다.
- ② 정답. 적재 속도를 위해 껐던 것을 되돌리고, 옵티마이저용 통계를 수집한다.
- ③ 계획 단계의 일이다.
- ④ 계획·설계 단계의 일이다.
