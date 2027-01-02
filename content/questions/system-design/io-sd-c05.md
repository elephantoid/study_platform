---
id: io-sd-c05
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
- sd-ratelimit
coreAnswerKo: rate limiting은 API 키·사용자별로 일정 시간에 받을 요청 수를 제한한다. 토큰 버킷은 정해진 속도로 토큰을 채워 버킷 크기만큼 버스트를 허용하고, 고정 윈도는 단순하지만 경계에서 한도의 두 배까지 몰릴 수 있다. 슬라이딩 윈도 카운터는 현재 구간 수에 직전 구간 수를 겹친 비율만큼 더해 최근 한 윈도의 요청 수를 추정한다. 초과 요청에는 보통 429를 준다.
pitfalls:
- 고정 윈도 카운터의 경계 문제(윈도 끝과 다음 윈도 시작에 몰리면 짧은 시간에 한도의 약 두 배)를 모른다
- rate limiting 과 load shedding 을 같은 것으로 본다 (전자는 미리 정한 키별·전역 한도로, 후자는 자원 포화·큐 적체 같은 현재 부하로 거절을 판단)
- 초과 요청을 조용히 버리거나 500 으로 돌려 클라이언트가 한도 초과인지 알 수 없게 한다
- 슬라이딩 윈도 로그가 요청마다 시각을 저장해 메모리를 많이 쓴다는 점을 놓친다
references:
- title: 'RFC 6585 §4: 429 Too Many Requests'
  url: https://www.rfc-editor.org/rfc/rfc6585
- title: 'RFC 9110 HTTP Semantics §9.2.2: Idempotent Methods'
  url: https://www.rfc-editor.org/rfc/rfc9110
- title: 'Amazon API Gateway: Throttle requests (token bucket, 429)'
  url: https://docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-request-throttling.html
- title: 'Microsoft Learn: Rate limiting middleware in ASP.NET Core (fixed window, sliding window, token bucket, concurrency)'
  url: https://learn.microsoft.com/en-us/aspnet/core/performance/rate-limit
- title: 'Redis tutorial: Rate limiting (fixed window, sliding window, token bucket)'
  url: https://redis.io/tutorials/howtos/ratelimiting/
- title: 'AWS Well-Architected Reliability Pillar: Implement emergency levers (load shedding, throttling)'
  url: https://docs.aws.amazon.com/wellarchitected/latest/reliability-pillar/rel_mitigate_interaction_failure_emergency_levers.html
- title: 'Envoy docs: Overload manager (resource-based load shedding)'
  url: https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/operations/overload_manager
- title: 'AWS SDKs and Tools Reference Guide: Retry behavior (exponential backoff with jitter, retry quota)'
  url: https://docs.aws.amazon.com/sdkref/latest/guide/feature-retry-behavior.html
- title: 'Stripe Engineering: Scaling your API with rate limiters'
  url: https://stripe.com/blog/rate-limiters
- title: 'Cloudflare blog: How we built rate limiting capable of scaling to millions of domains (sliding window counter)'
  url: https://blog.cloudflare.com/counting-things-a-lot-of-different-things/
rubric:
  mustHave:
  - 세 알고리즘의 동작과 장단점
  - 초과 시 응답(429, 재시도 안내)
  criteria:
  - id: c1
    desc: 토큰 버킷·고정 윈도·슬라이딩 윈도(로그 또는 카운터) 세 방식의 동작을 정확히 설명한다
    points: 4
    probeKo: "세 알고리즘이 각각 요청을 어떻게 세고 허용하는지 동작을 설명해 주시겠어요?"
  - id: c2
    desc: 세 방식의 장단점(버스트 허용, 경계 문제, 메모리, 정확도)을 비교한다
    points: 3
    probeKo: "세 방식을 비교하면 각각 어떤 상황에서 강하고 어떤 상황에서 약한가요?"
  - id: c3
    desc: 초과 시 응답(429, 재시도 시점을 안내할 수 있으면 Retry-After)과 클라이언트의 재시도 방식을 설명한다
    points: 3
    probeKo: "한도를 넘은 요청에 서버는 구체적으로 무엇을 돌려주고, 클라이언트는 언제 어떻게 다시 보내야 하나요?"
  modelAnswerKo: rate limiting 은 API 키나 사용자, IP 같은 키별로 일정 시간에 받을 요청 수를 제한해 한 사용자가 자원을 독점하거나 실수로 폭주하는 것을 막습니다. 토큰 버킷은 버킷에 정해진 속도로 토큰을 채우고 요청마다 하나씩 꺼내며, 비어 있으면 거절합니다. 버킷 크기만큼 순간 버스트를 허용하고 평균 속도는 채우는 속도로 묶이며, Stripe 와 Amazon API Gateway 가 이 방식을 공개했습니다. 고정 윈도는 1분 같은 구간마다 카운터를 세고 구간이 바뀌면 0 으로 되돌려 구현이 단순하지만, 한 구간의 끝과 다음 구간의 시작에 요청이 몰리면 짧은 시간에 한도의 약 두 배가 통과합니다. 슬라이딩 윈도 로그는 요청 시각을 모두 저장해 정확하지만 메모리를 많이 쓰고, 슬라이딩 윈도 카운터는 현재 구간의 요청 수에 직전 구간의 요청 수를 겹치는 비율만큼 더해 최근 1분의 요청 수를 추정합니다. Cloudflare 는 이 근사로 4억 건 중 0.003% 만 잘못 판정했다고 보고했습니다. 초과 요청에는 429 Too Many Requests 를 주고, 재시도 시점을 안내할 수 있으면 Retry-After 를 함께 줍니다. RFC 6585 에서 이 헤더는 선택입니다. 클라이언트는 Retry-After 가 있으면 그 시점을 지키고, 없으면 지터를 더한 지수 백오프로 재시도합니다.
followUps:
- id: io-sd-c05-f1
  order: 1
  promptMd: 한도가 분당 100건인 고정 윈도에서 경계 문제로 실제 몇 건까지 통과할 수 있나요? 슬라이딩 윈도 카운터는 이를 어떻게 줄이나요?
  hintKo: 00:59 와 01:00 직후에 요청이 몰리는 경우를 생각해 보세요.
  rubricKeywords:
  - 00:59 에 100건, 01:00 에 100건 → 약 1~2초 사이 200건
  - 직전 윈도 수 × 겹친 비율 + 현재 윈도 수로 근사
  - 직전 윈도 요청이 고르게 분포했다고 가정
  - 카운터 2개만 저장해 메모리 작음
  modelAnswerKo: 00:00~01:00 구간의 마지막 순간에 100건을 보내고 01:00 에 새 구간이 시작되자마자 100건을 더 보내면, 약 1~2초 사이에 200건이 통과합니다. 슬라이딩 윈도 카운터는 지금부터 1분 전까지를 하나의 윈도로 보고, 직전 구간의 요청 수에 그 구간이 현재 윈도와 겹치는 비율을 곱한 값과 현재 구간의 요청 수를 더해 판정합니다. 예를 들어 새 구간이 시작된 지 15초면 직전 구간 100건 × 45/60 = 75건이 남은 것으로 보고 현재 구간 요청과 합쳐 100을 넘으면 거절하므로, 경계 직후의 몰림을 막습니다. 직전 구간의 요청이 고르게 분포했다고 가정하는 근사이지만 키마다 카운터 두 개만 있으면 됩니다.
  maxScore: 10
- id: io-sd-c05-f2
  order: 2
  promptMd: rate limiter 와 load shedder 는 어떻게 다르고, 둘을 함께 쓴다면 어떤 순서로 두나요?
  hintKo: 무엇을 기준으로 거절을 판단하는지 보세요.
  rubricKeywords:
  - rate limiter 는 미리 정한 키별·전역 한도
  - load shedder 는 자원 포화·큐 적체 같은 현재 부하
  - 중요도가 낮은 요청부터 버림(중요 요청 보호)
  - '과부하 거절(예: 503)과 한도 초과(429)의 구분'
  - 값싼 한도 검사 뒤 과부하 시 shedding (가능한 설계)
  modelAnswerKo: rate limiter 는 사용자나 API 키별, 또는 전역으로 미리 정한 한도를 적용합니다. 시스템이 한가해도 한도를 넘은 요청은 거절해, 한 사용자가 남의 몫을 빼앗지 못하게 합니다. load shedder 는 요청 수 한도가 아니라 작업자 사용률이나 큐 적체 같은 현재 자원 상태를 보고, 과부하일 때 중요도가 낮은 요청부터 거절해 핵심 기능을 지킵니다. Stripe 는 공개한 설계에서 요청 속도 제한 외에 동시에 처리 중인 요청 수를 제한하는 concurrency limiter, 중요한 API 를 위해 전체 처리 용량의 일정 비율을 남겨 두는 fleet usage load shedder 를 함께 쓴다고 설명합니다. 순서가 정해진 것은 아니지만, 흔한 설계는 값싼 키별 한도 검사를 먼저 하고, 그것을 통과한 요청이라도 시스템이 포화면 load shedder 가 거절하는 것입니다. 응답도 구분해 한도 초과는 429, 과부하로 버린 요청은 503 으로 돌려줍니다.
  maxScore: 10
- id: io-sd-c05-f3
  order: 3
  promptMd: 제한 키를 IP 로 잡을 때와 API 키·사용자 ID 로 잡을 때 각각 어떤 문제가 있나요?
  hintKo: 여러 사용자가 한 IP 를 공유하는 경우와 키를 여러 개 만드는 경우를 떠올려 보세요.
  rubricKeywords:
  - NAT·프록시 뒤 사용자들이 IP 공유 → 무고한 사용자 차단
  - IP 는 로그인 전 요청·남용 방지에 필요
  - API 키·사용자 ID 는 공정한 배분
  - 키 여러 개 발급으로 우회 → 계정·조직 단위 한도
  - IP 회전·봇넷으로 IP 기준 우회 가능
  modelAnswerKo: IP 기준은 로그인 전 요청이나 무차별 대입 같은 남용을 막는 데 필요하지만, 회사 NAT 나 모바일 통신사 프록시 뒤의 많은 사용자가 한 IP 를 공유하면 무고한 사용자까지 막히고, 반대로 공격자는 IP 를 바꾸거나 봇넷을 써서 IP 기준 한도를 쉽게 우회합니다. API 키나 사용자 ID 기준은 고객별로 공정하게 나눌 수 있지만, 키를 여러 개 만들어 우회할 수 있으므로 계정이나 조직 단위의 상위 한도를 함께 둡니다. 또 엔드포인트마다 비용이 다르므로 비싼 엔드포인트에는 별도 한도를 둡니다. 실무에서는 여러 키를 겹쳐 적용합니다.
  maxScore: 10
---

## 문제

API rate limiting 에 쓰는 대표 알고리즘(토큰 버킷, 고정 윈도, 슬라이딩 윈도)을 비교하고, 한도를 넘은 요청에 서버가 어떻게 응답하고 클라이언트는 어떻게 재시도해야 하는지 설명하세요.

## 해설

| 알고리즘 | 동작 | 장점 | 단점 |
|---|---|---|---|
| 토큰 버킷 | 일정 속도로 토큰을 채우고 요청마다 하나씩(또는 배치 크기·모델 토큰 수 같은 요청 비용만큼) 소비, 모자라면 거절 | 버킷 크기만큼 버스트 허용, 평균 속도 제한, 상태가 작음(토큰 수·마지막 갱신 시각) | 버스트 크기와 채우는 속도 두 값을 정해야 함 |
| 리키 버킷 | 요청을 큐에 넣고 일정 속도로 내보냄 | 출력이 고르게 됨 | 버스트를 지연시키고 큐가 차면 거절 |
| 고정 윈도 카운터 | 구간(예: 1분)마다 카운터, 구간이 바뀌면 0 | 가장 단순, 원자적 증가 하나로 구현 | 경계에서 짧은 시간에 한도의 약 두 배 통과 |
| 슬라이딩 윈도 로그 | 요청 시각을 모두 저장하고 직전 한 윈도(예: 1분)의 개수를 셈 | 정확 | 요청마다 저장해 메모리 큼 |
| 슬라이딩 윈도 카운터 | 현재 구간 수 + 직전 구간 수 × 겹친 비율 | 카운터 두 개로 경계 문제 완화 | 직전 구간이 고르게 분포했다고 가정하는 근사 |

공개된 사례: Stripe 는 공개한 설계에서 사용자별 토큰 버킷을 쓰고, Amazon API Gateway 도 토큰 버킷으로 정상 속도와 버스트 한도를 둔다. API Gateway 문서는 이 한도가 보장된 상한이 아니라 최선 노력의 목표값이라고 밝힌다. Cloudflare 는 GET·SET·INCR 만으로 구현하려고 슬라이딩 윈도 카운터를 택했고, 4억 건 분석에서 잘못 허용·차단된 요청이 0.003% 였다고 보고한다.

**응답**: RFC 6585 는 429 Too Many Requests 를 정의하고, 다시 시도하기까지 기다릴 시간을 Retry-After 헤더로 줄 수 있다고 한다(MAY, 선택). 클라이언트는 Retry-After 가 있으면 그 시점을 지키고, 없으면 지터를 더한 지수 백오프로 재시도한다.

**load shedding 과의 차이**: rate limiter 는 미리 정한 키별·전역 한도를 적용하고, load shedder 는 자원 포화나 큐 적체 같은 현재 부하를 보고 덜 중요한 요청부터 거절한다. Stripe 는 두 장치를 함께 쓰는 설계를 공개했다.
