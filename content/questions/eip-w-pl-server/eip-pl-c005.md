---
id: eip-pl-c005
topicId: eip-w-pl-server
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.3.1
reviewTarget:
  cardId: eip-pl-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

배치 프로그램은 무엇이며 필수 요소와 실행 주기·스케줄러는 어떻게 되는가?

## 해설

**배치 프로그램**은 사용자와 상호작용 없이 대량의 데이터를 정해진 시점이나 조건에 **일괄 처리**하는 프로그램이다(정산, 통계 집계, 백업, 대량 메일 발송).

**필수 요소**

| 요소 | 뜻 |
|---|---|
| 대용량 데이터 | 대량의 데이터를 처리할 수 있어야 한다 |
| 자동화 | 심각한 오류 외에는 사람 개입 없이 동작한다 |
| 견고성 | 잘못된 데이터·중복을 정해진 예외 규칙으로 처리해 비정상 종료하지 않는다. 중단되면 재시작·복구할 수 있다 |
| 안정성·신뢰성 | 오류가 어디서 났는지 추적할 수 있다 |
| 성능 | 다른 작업을 방해하지 않고 정해진 시간 안에 끝난다 |

- **실행 방식**: 정기 배치(매일·매월), 이벤트성 배치(조건 충족 시), 온디맨드 배치(요청 시).
- **스케줄러**: 리눅스 **cron**(`분 시 일 월 요일 명령`, 예: `0 2 * * *` = 매일 02:00), Spring Batch + Quartz, 윈도우 작업 스케줄러.
