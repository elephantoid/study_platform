---
id: eip-db-q085
topicId: eip-w-db-migration
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.5.2.3
choices:
- 로그 검증
- 응용 프로그램 검증
- 값 검증
- 응용 데이터 검증
answerIndex: 2
reviewTarget:
  cardId: eip-db-c053
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

전환 전후 금액 열의 합계가 같은지, 코드 값이 허용 범위 안에 있는지 확인하는 검증은?

## 해설

정답: ③

- ① 추출·전환 로그의 처리 건수와 오류를 보는 검증이다.
- ② 응용 프로그램을 통해 전환 결과를 확인하는 검증이다.
- ③ 정답. 숫자 항목의 합계, 코드 값의 범위, 속성 변경에 따른 값을 확인한다.
- ④ 미리 정한 업무 규칙으로 데이터의 정합성을 확인하는 검증이다.
