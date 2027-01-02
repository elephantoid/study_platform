---
id: io-sd-c08
topicId: system-design
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- rs
reviewTarget:
  cardId: io-sd-c02
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 'Gemini(gemini-4-carbon high) 3회: 1차 P0 3건(공유 버킷에서 노드 단위 카나리, Redis 축출 삭제가 복제본에도 전파됨, SRE 호출·티켓 규칙 분리)과 P1 반영. 2차에서 남은 P1(공식 출처 보강, 재시도 데드라인과 재시도 예산 구분, 키 만료 뒤 재시도 위험) 반영. 3차는 반영 확인만 해 8장 모두 VERDICT correct'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 5건(요청 기반 예산과 시간 환산 구분, DynamoDB 정렬 키 충돌, 같은 DB 여도 결제사 승인 뒤 로컬 커밋 전 장애 등)과 P1 21건 반영, 2차 FIXED·PARTIAL 세부 보강'
  - 출처는 공식 문서(RFC, 벤더·프로젝트 문서, Google SRE 책) 기준. Stripe·Cloudflare 블로그는 그 회사 사례에만 씀. 원문 복제 의심 문장 없음
  at: '2026-12-31'
scopeRefs:
- sd-observability
coreAnswerKo: 'SLI는 사용자가 느끼는 서비스 수준을 재는 지표(예: 성공 비율), SLO는 그 목표값, SLA는 미달 시 보상 같은 결과를 정한 고객과의 약정이다. 1−SLO가 오류 예산이고 합의한 예산 정책으로 배포 속도를 정한다. 모니터링은 지연·트래픽·오류·포화의 황금 신호부터 보고, 메트릭은 추세·알림, 로그는 개별 사건, 트레이스는 요청 경로와 구간별 지연에 쓴다.'
pitfalls:
- SLO 를 100% 로 잡아 배포와 개선을 막는다
- 평균 지연만 보고 꼬리 지연(p99)의 악화를 놓친다
- 실패한 요청의 빠른 지연을 성공 요청 지연과 섞어 지연이 좋아진 것처럼 보이게 한다
- CPU 같은 내부 지표에만 알림을 걸고 사용자 영향(SLI)에는 걸지 않는다
- 트레이스 ID 를 메트릭 라벨로 붙여 시계열 수를 폭증시킨다 (메트릭은 exemplar 로 연결)
references:
- title: 'Google SRE Book: Service Level Objectives'
  url: https://sre.google/sre-book/service-level-objectives/
- title: 'Google SRE Workbook: Implementing SLOs (good events / valid events)'
  url: https://sre.google/workbook/implementing-slos/
- title: 'Google SRE Book: Monitoring Distributed Systems (four golden signals)'
  url: https://sre.google/sre-book/monitoring-distributed-systems/
- title: 'Google SRE Workbook: Example error budget policy'
  url: https://sre.google/workbook/error-budget-policy/
- title: 'OpenTelemetry docs: Signals (traces, metrics, logs)'
  url: https://opentelemetry.io/docs/concepts/signals/
- title: 'W3C Recommendation: Trace Context (traceparent)'
  url: https://www.w3.org/TR/trace-context/
- title: 'OpenTelemetry docs: Sampling (head and tail sampling)'
  url: https://opentelemetry.io/docs/concepts/sampling/
- title: 'OpenTelemetry spec: Metrics data model (exemplars)'
  url: https://opentelemetry.io/docs/specs/otel/metrics/data-model/
rubric:
  mustHave:
  - SLI·SLO·SLA 구분
  - 오류 예산의 의미
  - 네 가지 황금 신호
  - 메트릭·로그·트레이스 역할 구분
  criteria:
  - id: c1
    desc: SLI·SLO·SLA 를 예와 함께 구분한다
    points: 3
    probeKo: "SLI, SLO, SLA 셋을 한 서비스의 예로 구분해 주시겠어요?"
  - id: c2
    desc: 오류 예산(좋은 이벤트 비율 SLO 의 1−SLO)과 사전에 합의한 예산 정책으로 배포·안정성을 판단하는 방법을 설명한다
    points: 3
    probeKo: "오류 예산은 구체적으로 어떻게 계산하고, 팀은 그 값을 보고 무엇을 결정하나요?"
  - id: c3
    desc: 네 가지 황금 신호를 각각의 측정 예와 함께 설명한다
    points: 2
    probeKo: "서비스를 모니터링할 때 가장 먼저 볼 신호들을 꼽고, 각각 무엇으로 재는지 말씀해 주시겠어요?"
  - id: c4
    desc: 메트릭(추세·알림)·로그(개별 사건 상세)·트레이스(분산 요청 경로·구간 지연)의 역할과 쓰임새를 구분한다
    points: 2
    probeKo: "메트릭, 로그, 트레이스는 각각 어떤 질문에 답할 때 쓰나요?"
  modelAnswerKo: 예를 들어 결제 API 라면 SLI 는 '유효 요청 중 성공한 비율' 이나 '300ms 안에 성공한 요청의 비율' 처럼 사용자가 실제로 느끼는 것을 잰 지표입니다. SLO 는 그 목표로 '30일 동안 성공 비율 99.9% 이상' 이고, SLA 는 고객과 맺은 약정으로 '월 가용성 99.5% 미만이면 요금 일부 환불' 처럼 서비스 수준과 미달 시 결과를 정합니다. 내부 SLO 를 SLA 보다 엄격하게 잡는 것은 계약을 어기기 전에 먼저 대응할 여유를 두기 위해서입니다. SLO 를 이렇게 좋은 이벤트의 비율로 표현하면 1 − SLO, 여기서는 0.1% 가 허용되는 나쁜 이벤트 비율, 즉 오류 예산입니다. 지연 목표도 처음부터 '300ms 이하로 성공한 요청 비율 ≥ 99%' 처럼 이벤트 기준으로, 경계값 포함 여부까지 정의하면 예산으로 셀 수 있습니다. 100% 를 목표로 하면 보통 비용이 크게 늘고 변경 속도가 떨어지므로 예산을 두고, 예산을 다 쓰거나 빠르게 쓰는 중일 때 무엇을 할지(배포 중단, 안정화 우선)를 미리 정책으로 합의해 둡니다. 모니터링은 네 가지 황금 신호부터 봅니다. 지연은 성공·실패 요청을 나눠 백분위수로, 트래픽은 초당 유효 요청 수로, 오류는 실패 요청 비율로, 포화는 메모리나 I/O 처럼 가장 부족한 자원의 사용률이나 대기열 길이로 잽니다. 도구로는 메트릭으로 추세와 알림을 보고, 로그로 개별 사건을 보며, 트레이스로 요청 하나가 여러 서비스를 거친 경로와 구간별 시간을 봅니다.
followUps:
- id: io-sd-c08-f1
  order: 1
  promptMd: 지연 SLI 를 평균으로 잡으면 어떤 문제가 있나요? 어디에서 측정해야 하나요?
  hintKo: 분포의 꼬리와, 사용자와 측정 지점 사이의 거리를 생각해 보세요.
  rubricKeywords:
  - 평균은 꼬리 지연 악화를 가림
  - p99·p99.9 같은 백분위수
  - 성공·실패 요청 지연 분리
  - 측정 지점이 사용자에 가까울수록 정확(LB·클라이언트)
  - 서버 내부 측정은 네트워크·큐 대기 누락
  modelAnswerKo: 평균은 대부분의 빠른 요청에 묻혀 일부 사용자의 느린 요청이 크게 나빠져도 거의 변하지 않습니다. 그래서 분포는 p50 과 p99·p99.9 같은 높은 백분위수로 함께 살피고, 오류 예산과 연결하는 지연 SLI 는 '300ms 이하로 성공한 유효 요청 비율' 처럼 이벤트 비율로 정의합니다. 실패한 요청은 빨리 끝나는 경우가 많으므로 성공 요청과 나눠 봐야 지연이 좋아진 것처럼 착각하지 않습니다. 측정 지점은 사용자에 가까울수록 실제 경험에 가깝습니다. 서버 내부에서만 재면 네트워크나 로드 밸런서 대기열에서 쓴 시간이 빠지므로, 로드 밸런서 로그나 클라이언트 측정을 함께 씁니다.
  maxScore: 10
- id: io-sd-c08-f2
  order: 2
  promptMd: 오류 예산을 다 썼습니다. 팀은 무엇을 바꿔야 하나요?
  hintKo: 오류 예산이 누구의 합의인지 생각해 보세요.
  rubricKeywords:
  - 사전에 합의한 오류 예산 정책대로 실행
  - 새 기능 배포 중단·속도 조절(긴급·보안 수정 예외)
  - 안정성 작업 우선(원인 수정, 테스트, 롤백 자동화)
  - 예산 소진 원인 분석
  - SLO 자체가 적절한지 재검토
  modelAnswerKo: 오류 예산은 제품 팀과 운영 팀이 미리 합의한 '이만큼은 실패해도 된다' 는 한도이므로, 다 쓰면 합의한 정책대로 움직입니다. Google SRE 워크북의 예시 정책은 직전 4주 동안 예산을 넘기면 긴급 수정과 보안 수정을 빼고 변경과 배포를 멈추고, SLO 안으로 돌아올 때까지 안정성 작업에 집중합니다. 예산을 소진시킨 장애의 원인을 분석해 고치고, 테스트와 롤백 자동화를 보강합니다. 예산을 자주 다 쓴다면 시스템을 고칠지, SLO 가 사용자에게 실제로 필요한 수준보다 높게 잡혔는지도 다시 봅니다. 정책을 미리 정해 두어야 매번 협상하지 않습니다.
  maxScore: 10
- id: io-sd-c08-f3
  order: 3
  promptMd: 요청이 여러 마이크로서비스를 거칠 때 어떤 서비스가 느린지 어떻게 찾나요?
  hintKo: 요청 하나를 끝까지 따라가는 신호가 필요합니다.
  rubricKeywords:
  - 분산 트레이싱(트레이스·스팬)
  - 트레이스 컨텍스트 전파(트레이스 ID, 부모 스팬 ID, 샘플링 플래그; W3C traceparent)
  - 중첩·병렬 스팬은 임계 경로와 자기 시간으로 해석
  - 테일 샘플링으로 느리거나 실패한 트레이스 선별
  - 로그엔 트레이스·스팬 ID, 메트릭은 exemplar 로 연결
  modelAnswerKo: 분산 트레이싱을 씁니다. 요청이 들어올 때 트레이스를 시작하고, 서비스를 호출할 때마다 트레이스 ID, 부모 스팬 ID, 샘플링 여부 플래그(trace-flags)를 담은 트레이스 컨텍스트를 헤더로 넘깁니다(W3C traceparent). 그러면 각 서비스가 자기 구간을 스팬으로 기록해 요청 하나의 전체 경로가 트리로 남습니다. 스팬은 중첩되고 병렬로 실행될 수 있으므로 가장 긴 스팬이 곧 병목은 아닙니다. 요청 시간을 결정하는 임계 경로와, 자식 스팬을 뺀 각 스팬의 자기 시간을 봐야 합니다. 모든 요청을 남기면 비용이 크므로 샘플링하는데, 트레이스가 끝난 뒤 결과를 보고 느리거나 실패한 트레이스를 설정한 정책에 따라 우선 남기는 테일 샘플링을 씁니다. 테일 샘플링은 같은 트레이스 ID 의 스팬을 같은 수집기 인스턴스로 모아야 하고, 늦게 도착하거나 빠진 스팬이나 수집기 용량 때문에 여전히 놓칠 수 있습니다. 로그에는 트레이스·스팬 ID 를 넣고, 집계 메트릭은 exemplar 로 대표 트레이스를 가리키게 해 세 신호를 오갑니다.
  maxScore: 10
---

## 문제

SLI, SLO, SLA 의 차이를 설명하고, 오류 예산(error budget)이 무엇이고 어떻게 활용하는지 말하세요. 서비스를 모니터링할 때 무엇부터 보고, 메트릭·로그·트레이스를 각각 어디에 쓰는지도 설명하세요.

## 해설

| 용어 | 뜻 | 예 (결제 API) |
|---|---|---|
| SLI (지표) | 서비스 수준을 재는 양적 지표 | 유효 요청 중 성공 비율, 300ms 이내에 성공한 요청 비율 |
| SLO (목표) | SLI 의 목표값이나 범위 | 30일 성공 비율 ≥ 99.9%, 300ms 이내 성공 요청 비율 ≥ 99% |
| SLA (약정) | 서비스 수준과 미달 시 보상 등 결과를 정한 고객과의 약정 | 월 가용성 99.5% 미만이면 요금 일부 환불 |

내부 SLO 는 계약을 어기기 전에 먼저 대응할 여유를 두려고 SLA 보다 엄격하게 잡는다(99.9% 대 99.5%).

**오류 예산**: SLO 를 좋은 이벤트의 비율(성공 비율, 300ms 이내 성공 비율)로 표현하면 1 − SLO 가 허용되는 나쁜 이벤트 비율, 즉 오류 예산이다. 99.9% SLO 라면 30일 유효 요청의 0.1% 가 예산이다. 지연 목표는 `p99 < 300ms` 같은 백분위수 대신 처음부터 '300ms 이하로 성공한 요청 비율 ≥ 99%' 처럼 이벤트 기준으로 정의하고 경계값 포함 여부도 정한다(Google SRE Workbook, Implementing SLOs). 구간별 백분위수(예: 5분 p99)는 인스턴스나 시간 창 사이에 더하거나 평균 낼 수 없고 히스토그램 보간 오차도 섞여, 30일 요청 기준 예산으로 바꾸기 어렵다. 100% 목표는 비용이 급격히 늘고 변경을 어렵게 하므로 보통 피한다(Google SRE, Service Level Objectives). 예산을 다 썼거나 빠르게 소진 중일 때의 조치는 사전에 합의한 오류 예산 정책으로 정한다. SRE 워크북의 예시 정책은 직전 4주 동안 예산을 넘기면 긴급·보안 수정 외의 변경과 배포를 멈춘다.

**네 가지 황금 신호** (Google SRE, Monitoring Distributed Systems): 사용자 대상 서비스의 상태를 가장 적은 지표로 볼 때 먼저 고르는 네 가지다.
- 지연: 요청 처리 시간. 성공 요청과 실패 요청을 나눠 백분위수(p50, p99, p99.9)로 본다. 평균은 꼬리 지연의 악화를 가린다.
- 트래픽: 수요의 크기. 예: 초당 유효 요청 수.
- 오류: 실패한 요청의 비율. 명시적 실패(500)뿐 아니라 잘못된 내용 같은 암묵적 실패도 포함한다.
- 포화: 가장 부족한 자원(메모리, I/O 등)이 얼마나 찼는가. 예: 사용률, 대기열 길이.

**세 가지 신호** (OpenTelemetry): 메트릭은 시간에 따른 수치로 추세와 알림에, 로그는 개별 사건 기록으로 원인 분석에, 트레이스는 요청 하나가 여러 서비스를 거친 경로와 구간별 시간으로 병목 위치를 찾는 데 쓴다.
- 트레이스 컨텍스트(트레이스 ID, 부모 스팬 ID, 샘플링 여부를 담는 trace-flags)를 서비스 호출마다 전파한다(W3C Trace Context).
- 로그에는 트레이스·스팬 ID 를 넣는다. 집계 메트릭에는 트레이스 ID 를 라벨로 넣지 않고, exemplar 로 대표 트레이스를 연결한다.
- 샘플링은 시작 시점에 정하는 헤드 샘플링과, 트레이스가 끝난 뒤 느리거나 실패한 것을 고르는 테일 샘플링이 있다. 테일 샘플링은 같은 트레이스의 스팬을 한 수집기 인스턴스로 모아야 해서 트레이스 ID 기준 라우팅이 필요하다.
