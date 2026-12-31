---
id: eip-ism-q058
topicId: eip-w-ism-itpm
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.4.1
choices:
- '주제 중심: 업무 처리 단위가 아니라 고객·상품 같은 분석 주제별로 데이터를 모은다'
- '통합: 여러 운영 시스템의 데이터를 형식과 코드를 맞춰 하나로 모은다'
- '시간성: 시점별 이력을 보존해 시간에 따른 변화를 분석한다'
- '휘발성: 운영 거래가 일어날 때마다 분석용 이력을 최신 값으로 덮어쓴다'
answerIndex: 3
reviewTarget:
  cardId: eip-ism-c007
status: draft
hidden:
  reason: PR #92 2차 교차 검수에서 두 번 FAIL(다른 시험 복원 문항과 구성이 비슷하다는 지적). 출처 독립성이 확인되지 않아 숨긴다
  decidedBy: human
  date: '2026-12-31'
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-17'
---

## 문제

데이터 웨어하우스의 특징으로 옳지 않은 것은?

## 해설

정답: ④

- ① 옳다. 데이터 웨어하우스는 분석 주제 중심(subject-oriented)이다.
- ② 옳다. 통합(integrated)은 데이터 웨어하우스의 특징이다.
- ③ 옳다. 시간성(time-variant)은 데이터 웨어하우스의 특징이다.
- ④ 정답(옳지 않은 설명). 데이터 웨어하우스는 비휘발성(non-volatile)이다. 적재한 이력을 분석용으로 보존하며, 운영 거래마다 덮어쓰지 않는다. 정기 적재나 오류 정정 때의 갱신·삭제는 있을 수 있다.
