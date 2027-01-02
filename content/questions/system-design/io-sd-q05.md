---
id: io-sd-q05
topicId: system-design
sourceId: interview-original
type: open
difficulty: advanced
roles:
- mle
- rs
reviewTarget:
  cardId: io-sd-c05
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
coreAnswerKo: 게이트웨이 노드가 많으면 노드별 카운터로는 키별 한도를 맞출 수 없어 Redis 같은 공유 저장소에 키별 토큰 버킷을 두고 Lua 스크립트로 판정·갱신을 원자적으로 한다. 노드 앞단의 로컬 버킷은 로컬에서 거절한 요청의 원격 호출을 줄인다. 저장소 장애 시 로컬 한도로 받을지(fail open) 거절할지는 남용 위험으로 정한다.
pitfalls:
- 게이트웨이 노드마다 같은 한도로 따로 세서 전체 허용량이 노드 수 배로 늘어난다
- 읽고-비교하고-쓰는 단계를 원자적으로 하지 않아 동시 요청이 한도를 넘는다
- rate limit 저장소 장애가 전체 API 장애로 번지게 한다
- 키를 샤드에 고르게 나누면 단일 핫 키 문제도 풀린다고 생각한다
- API 키 전체를 메트릭 라벨로 써서 시계열 수를 폭증시킨다
references:
- title: 'Envoy: Global rate limiting (local + global)'
  url: https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/other_features/global_rate_limiting
- title: 'Envoy docs: Local rate limit filter (filter_enabled vs filter_enforced shadow mode)'
  url: https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/local_rate_limit_filter
- title: 'Redis docs: Scripting with Lua (atomic execution)'
  url: https://redis.io/docs/latest/develop/programmability/eval-intro/
- title: 'Redis docs: INCR (rate limiter patterns, INCR+EXPIRE race)'
  url: https://redis.io/docs/latest/commands/incr/
- title: 'Redis docs: WAIT (replication is not strong consistency)'
  url: https://redis.io/docs/latest/commands/wait/
- title: 'Amazon API Gateway: Throttle requests (token bucket, 429)'
  url: https://docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-request-throttling.html
- title: 'RFC 6585 §4: 429 Too Many Requests'
  url: https://www.rfc-editor.org/rfc/rfc6585
- title: 'RFC 9110 HTTP Semantics §9.2.2: Idempotent Methods'
  url: https://www.rfc-editor.org/rfc/rfc9110
- title: 'AWS SDKs and Tools Reference Guide: Retry behavior (exponential backoff with jitter, retry quota)'
  url: https://docs.aws.amazon.com/sdkref/latest/guide/feature-retry-behavior.html
- title: 'Prometheus docs: Instrumentation (label cardinality)'
  url: https://prometheus.io/docs/practices/instrumentation/
rubric:
  mustHave:
  - 공유 상태 + 원자적 갱신
  - 저장소 장애 시 동작 결정
  criteria:
  - id: c1
    desc: 노드별 카운터의 문제와 한도 파라미터(속도 r, 버킷 B, 이동 창 상한)를 짚고, 공유 저장소에 키별 상태를 두는 구조를 설명한다
    points: 2
    probeKo: "100대의 노드가 같은 한도를 지키려면 상태를 어디에 어떻게 두겠습니까? 한도를 나타낼 값들도 정해 주세요."
  - id: c2
    desc: 판정과 갱신을 원자적으로 하는 방법(토큰 계산과 유휴 키 만료를 Lua 스크립트 하나로, 저장소 시각 사용. 카운터 창이면 증가와 만료도 함께)을 설명한다
    points: 2
    probeKo: "여러 노드가 같은 키를 동시에 검사하고 차감할 때 한도가 새지 않게 하려면 어떻게 하겠습니까?"
  - id: c3
    desc: 로컬 버킷·몫 선할당 등으로 지연과 저장소 부하를 줄이는 방법과 대가, 단일 핫 키 대응을 말한다
    points: 2
    probeKo: "요청마다 중앙 저장소를 거치면 지연과 부하가 커지는데, 이를 낮출 방법과 그 대가는 무엇인가요? 요청이 특정 키 하나에 몰리면요?"
  - id: c4
    desc: 저장소 장애 시 fail open·fail closed 판단과 그때의 실제 허용량을 말한다
    points: 2
    probeKo: "rate limiter 가 쓰는 저장소가 죽으면 요청을 어떻게 처리하겠습니까? 그 결정의 근거와, 그때 실제로 통과되는 양도 말씀해 주세요."
  - id: c5
    desc: 응답(429·Retry-After, 판정 불가와 한도 초과의 구분)과 운영(메트릭 집계 단위, 한도 변경 절차)을 다룬다
    points: 2
    probeKo: "초과나 장애 상황에서 클라이언트에게 무엇을 돌려주고, 운영 중에는 무엇을 재며 한도는 어떻게 바꾸겠습니까?"
  modelAnswerKo: 한도는 토큰 버킷으로 채우는 속도 r = 1000/60 토큰/초, 버킷 B = 100 입니다. 가득 찬 버킷에서 시작하면 60초에 최대 1,100건이 통과하므로, 어떤 60초에도 1,000건 이하가 요구사항이면 이동 창 상한을 따로 둡니다. 노드 100대가 같은 한도로 따로 세면 키 하나가 노드 정상 속도의 합인 분당 100 × 1,000건까지 받으므로 키별 상태를 Redis 같은 공유 저장소에 둡니다. 토큰 수와 마지막 갱신 시각을 저장하고, 경과 시간만큼 채운 뒤 하나를 꺼내는 계산을 Lua 스크립트 하나로 실행해 원자적으로 판정하며, 시각은 저장소 쪽 값(Redis TIME)을 쓰고 유휴 키에는 B/r = 6초 이상의 만료를 겁니다. Redis 복제는 비동기라 장애 조치 때 최근 갱신을 잃을 수 있습니다. Envoy 문서처럼 노드 앞단에 키별 전체 한도 근처로 넉넉히 잡은 거친 로컬 버킷을 두면 로컬에서 거절한 요청은 저장소에 가지 않습니다. 전역 한도의 1/N(분당 10건, 버스트 1)로 나누면 한 노드에 붙은 클라이언트가 막히므로 그렇게 나누지 않습니다. 저장소 왕복을 더 줄이려면 중앙에서 몫을 차감해 노드에 빌려주고 만료시키는 선할당을 씁니다. 키를 샤드에 고르게 나눠도 큰 고객의 키 하나는 한 샤드에 남으므로, 그런 키는 선할당으로 호출을 줄이거나 한도를 하위 키 N개로 나눕니다. 저장소가 죽으면 기본은 로컬 한도로 받는 fail open 이고, 이때 전체 허용량은 활성 노드 로컬 버킷의 합이라 전역 한도를 넘을 수 있습니다. 로그인처럼 남용 비용이 큰 엔드포인트는 fail closed 로 두되, 한도 초과는 429 와 재시도 시점(Retry-After)으로, 판정 불가는 503 으로 구분합니다. 메트릭은 엔드포인트·정책 단위로 모읍니다. 버킷은 모든 노드가 공유하므로 한도 변경은 노드 일부가 아니라 고객 코호트별로 단계적으로 올리거나 shadow 모드로 먼저 검증하고, 되돌릴 수 있게 합니다.
followUps:
- id: io-sd-q05-f1
  order: 1
  promptMd: Redis 클러스터가 몇 분간 응답하지 않습니다. rate limiter 는 어떻게 동작해야 하나요?
  hintKo: rate limiter 가 보호하려는 것과 rate limiter 때문에 생기는 장애를 비교해 보세요.
  rubricKeywords:
  - 짧은 타임아웃으로 저장소 대기가 API 지연으로 번지지 않게
  - 기본은 fail open + 로컬 한도
  - 전체 허용량 = 활성 노드 로컬 버킷의 합(1/N 분할은 고정된 클라이언트를 막음)
  - 남용 비용이 큰 엔드포인트는 fail closed, 판정 불가 응답은 429 와 구분
  - 복구 후 버킷 상태 영향
  modelAnswerKo: 'rate limiter 는 보조 장치이므로 저장소 장애가 API 전체 장애로 번지면 안 됩니다. 저장소 호출에 짧은 타임아웃을 두고, 실패하면 노드의 로컬 토큰 버킷만으로 판정하는 fail open 으로 계속 받습니다. 이때 전체 허용량은 활성 노드들의 로컬 버킷 합계라 전역 한도를 넘을 수 있습니다. 그렇다고 로컬 한도를 전역 한도의 1/N(분당 10건, 버스트 1)로 잡으면 한 노드로만 오는 클라이언트가 막히므로, R/N 보다 넉넉한 배수를 두고 전역 초과를 감수하거나 키를 일관된 해시로 한 노드에 보내 그 노드가 키의 전체 한도를 지키게 합니다. 로그인 시도나 비싼 작업처럼 남용되면 피해가 큰 엔드포인트는 거절하는 fail closed 로 두고, 이때는 한도 초과가 아니라 판정할 수 없어서 거절한 것이므로 429 와 다른 응답(예: 503)으로 구분합니다. 저장소 오류율에 경보를 걸고, 복구 뒤 버킷이 가득 찬 상태로 다시 시작되면 잠깐 버스트가 허용된다는 점도 감안합니다.'
  maxScore: 10
- id: io-sd-q05-f2
  order: 2
  promptMd: 고객이 한도를 늘려 달라고 하면 어떤 정보를 보고 정하고, 어떻게 안전하게 적용하고 되돌리나요?
  hintKo: 평균 속도와 버스트, 우리 시스템의 여유, 그리고 바꾸는 절차를 함께 보세요.
  rubricKeywords:
  - 고객의 실제 사용 패턴(평균·피크·버스트)
  - 엔드포인트 비용과 시스템 여유 용량
  - 버스트(버킷 크기)와 속도 분리 조정
  - 설정 버전 관리, 모든 노드 동시·단계적 적용 또는 shadow 검증, 롤백
  - 롤백·축소 시 기존 잔량을 새 버킷 크기로 자름
  modelAnswerKo: 먼저 고객의 실제 사용 패턴, 즉 평균 속도와 피크, 버스트 크기를 봅니다. 평균은 낮은데 가끔 몰리는 고객이라면 채우는 속도는 그대로 두고 버킷 크기만 늘리면 됩니다. 비싼 엔드포인트인지, 우리 시스템에 그만큼의 여유가 있는지도 확인합니다. 한도는 코드가 아니라 버전이 붙은 설정으로 관리해 배포 없이 바꾸고, 버킷은 모든 노드가 공유하므로 일부 노드에만 새 버전을 거는 카나리는 노드마다 판정이 달라져 의미가 없습니다. 새 버전은 모든 노드에 함께 적용하되 1,000 → 2,000 → 5,000 처럼 단계적으로 올리거나, 먼저 shadow 모드로 새 한도의 판정만 기록해 보고, 거절 수와 하위 서비스 부하를 보며 넓히거나 이전 버전으로 되돌립니다. 되돌리거나 버킷 크기를 줄일 때는 기존 버킷의 잔량을 새 크기로 잘라야 옛 한도의 버스트가 남지 않습니다.
  maxScore: 10
- id: io-sd-q05-f3
  order: 3
  promptMd: 클라이언트 SDK 쪽에서는 429 를 받았을 때 무엇을 해야 하나요?
  hintKo: 서버가 준 정보를 어떻게 쓸지, 여러 클라이언트가 동시에 재시도하면 어떻게 될지 생각해 보세요.
  rubricKeywords:
  - Retry-After 가 있으면 존중
  - 없으면 지수 백오프 + 지터
  - 최대 재시도 횟수
  - 남은 한도 헤더로 미리 속도 조절
  - 요청 전체 데드라인과 클라이언트 재시도 예산(비율·토큰 상한), 멱등 키 유지
  modelAnswerKo: Retry-After 가 있으면 그 시간만큼 기다린 뒤 다시 보냅니다. 없으면 지수 백오프에 지터를 더해 여러 클라이언트가 같은 순간에 다시 몰리지 않게 하고, 최대 재시도 횟수와 요청 전체의 데드라인, 그리고 클라이언트 단위의 재시도 예산(전체 요청 대비 재시도 비율이나 토큰 상한)을 둡니다. 서버가 남은 한도를 헤더로 알려 준다면 0 에 가까워질 때 스스로 속도를 늦춰 429 자체를 줄입니다. 게이트웨이 rate limiter 가 실행 전에 거절한 429 라면 다시 보내도 중복이 생기지 않지만, 그것은 API 계약이 보장할 때의 이야기이고 같은 재시도 로직이 결과를 모르는 타임아웃에도 쓰이므로, 결제처럼 멱등하지 않은 요청은 서버가 멱등 키를 지원할 때 같은 작업 동안 같은 키를 유지해 보냅니다.
  maxScore: 10
---

## 문제

API 게이트웨이 노드 100대가 있고, API 키마다 정상 속도 분당 1,000건에 순간 버스트 100건을 허용하는 한도를 걸어야 합니다. 분산 환경에서 이 한도를 지키는 rate limiter 를 설계하세요. 지연, 정확도, rate limiter 자체의 장애, 그리고 초과·장애 응답과 운영(메트릭, 한도 변경)을 어떻게 다룰지도 말하세요.

## 해설

**한도 파라미터**: 토큰 버킷이면 채우는 속도 r = 1000/60 토큰/초(약 16.7), 버킷 크기 B = 100 이다. 가득 찬 버킷에서 시작하면 60초에 최대 1,000 + 100 = 1,100건이 통과할 수 있다. "어떤 60초에도 1,000건 이하" 가 요구사항이면 슬라이딩 윈도 같은 이동 창 상한을 함께 둔다.

**왜 공유 상태가 필요한가**: 노드마다 같은 한도로 따로 세면 키 하나가 노드 정상 속도의 합, 즉 분당 100 × 1,000건까지 받는다. 키별 상태를 공유 저장소(예: Redis)에 두고 모든 노드가 같은 값을 본다.

**원자적 판정**: 토큰 버킷이면 키별로 (토큰 수, 마지막 갱신 시각)을 저장하고, 요청마다 "경과 시간만큼 채우기 → 한 개 꺼내기 → 결과 저장" 을 한 번에 해야 한다. 나눠서 하면 동시 요청이 같은 토큰을 쓴다. Redis 는 Lua 스크립트를 원자적으로 실행하므로 이 계산을 스크립트 하나로 만들고, 시각은 노드 시계 대신 저장소 쪽 값(Redis TIME)을 써서 시계 차이를 피한다. 유휴 키에는 B/r = 6초 이상의 만료를 걸어 메모리를 회수한다(만료된 키는 가득 찬 버킷과 같다). 고정 윈도라면 키에 구간 번호를 넣고(예: `key:분`) INCR 와 만료 설정을 MULTI 나 Lua 로 묶는다. INCR 뒤 EXPIRE 전에 실패하면 만료 없는 키가 남는다(Redis INCR 문서).

원자성은 정상 동작 중의 보장이다. Redis 복제는 비동기라 장애 조치 때 복제되지 않은 최근 갱신이 사라질 수 있고(WAIT 문서), 그 순간 한도가 느슨해진다. 엄격한 한도가 필요하면 이 경우를 설계에 넣는다.

**지연과 부하 줄이기**

| 방법 | 효과 | 대가 |
|---|---|---|
| 노드 앞단에 거친 로컬 토큰 버킷(Envoy 문서가 제시하는 2단계 구성). 키별 전체 한도 근처로 넉넉히 잡음 | 로컬에서 거절한 요청은 전역 저장소에 가지 않아, 큰 버스트가 저장소를 덮치지 않음 | 1/N 로 나누면 한 노드에 붙은 클라이언트가 분당 10건·버스트 1 로 막힘. 로컬 한도 튜닝 필요 |
| 몫 선할당: 중앙에서 몫을 차감해 노드에 빌려주고 만료 | 요청마다 왕복 없음. 빌려준 몫의 합을 한도 안에서 관리하면 전역 속도에 가깝게 유지 | 노드가 몫을 모아 한꺼번에 쓰면 순간 버스트가 B 를 넘을 수 있어 몫 크기·만료를 짧게 둠. 다 쓰지 못한 몫이 묶여 다른 노드가 거절될 수 있음 |
| 사후 보고: 노드가 사용량만 주기적으로 보고 | 요청마다 왕복 없음 | 보고 주기 동안 전역 한도 초과 허용 |

**단일 핫 키**: 키를 샤드에 고르게 배치해도 큰 고객의 키 하나는 한 샤드에 남는다. 그런 키는 몫 선할당으로 샤드 호출을 줄이거나, 한도를 하위 키 N개(각 1/N)로 나눠 여러 샤드에 둔다. 하위 키 사이 치우침만큼 정확도가 떨어진다.

정확한 한도와 낮은 지연은 맞바꾸는 관계다. Amazon API Gateway 도 한도를 보장된 상한이 아닌 최선 노력의 목표값으로 설명한다.

**장애 시 동작**: rate limit 저장소에 짧은 타임아웃을 둔다. 실패하면 기본은 로컬 한도로만 판정하는 fail open(가용성 우선)이고, 이때 전체 허용량은 활성 노드 로컬 버킷의 합이라 전역 한도를 넘을 수 있다. 줄이려면 로컬 대체 한도를 R/N 보다 넉넉한 배수로 두고 초과를 감수하거나, 키를 일관된 해시로 한 노드에 보내 그 노드가 전체 한도를 지키게 한다. 로그인 시도처럼 남용 피해가 큰 엔드포인트는 fail closed 로 두되, 판정할 수 없어 거절한 것은 한도 초과(429)와 다른 응답(예: 503)으로 구분한다.

**응답과 운영**
- 429 Too Many Requests 와 재시도 시점을 안내할 수 있으면 Retry-After(RFC 6585), 남은 한도를 알려 주는 헤더.
- 메트릭은 엔드포인트·정책 단위로 집계한다. API 키 전체를 라벨로 쓰면 시계열 수가 폭증한다(Prometheus 계측 지침). 특정 키의 거절은 제한된 진단 로그로 본다.
- 한도는 버전이 붙은 설정으로 관리한다. 버킷을 모든 노드가 공유하므로 노드 일부에만 새 한도를 거는 카나리는 성립하지 않는다. 모든 노드에 같은 버전을 적용하되 고객 코호트별로 단계적으로 올리거나 shadow(판정만 기록) 모드로 먼저 검증하고, 되돌릴 수 있게 한다. 버킷 크기를 줄이면 기존 잔량을 새 크기로 자른다.
