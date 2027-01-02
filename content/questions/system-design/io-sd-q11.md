---
id: io-sd-q11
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
  - 'Gemini(gemini-4-carbon high) 2회: 1차에서 c10·c12 correct, 나머지 6장 needs-fix. 반영 내용은 서로 다른 RPC 의 데드라인 전파, DNS 남은 TTL·serve-stale, 가중치 라우팅 단서, 큐 적체 해소 시간과 FIFO 대기 구분 등. 2차는 8장 모두 VERDICT correct'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 7건(TTL 하한 표현, CloudFront 최소 TTL 이 개인화 응답을 캐시하는 문제, 적체 10시간과 새 메시지 대기 구분, 적응형 스로틀링의 requests 계수, DETACH 는 데이터를 남김, S3 만료는 비동기, DynamoDB TTL 은 보통 며칠 안)과 P1 반영. 2차 FIXED·PARTIAL 세부 보강'
  - 출처는 공식 문서(RFC 1035·6891·9110·9111·9745, Route 53·CloudFront·S3·SQS·DynamoDB·PostgreSQL·gRPC 문서, Google SRE 책, Mitzenmacher 2001 논문) 기준. 확인되지 않은 벤더 동작 주장은 넣지 않음
  at: '2027-01-01'
scopeRefs:
- sd-ratelimit
coreAnswerKo: 재시도하는 호출 경계 다섯 곳이 각각 3번 시도하면 DB가 느려질 때 부하가 3^5=243배까지 커진다. 재시도는 멱등한 요청만 한 단계에서, 지터를 넣은 지수 백오프와 횟수 상한으로 하고, 클라이언트별 재시도 비율을 10% 같은 예산으로 묶는다. 클라이언트는 거절 비율이 높으면 스스로 요청을 줄이고(적응형 스로틀링), 데드라인을 전파해 시간이 지난 요청을 버린다.
pitfalls:
- 모든 계층이 각자 재시도해 부하가 곱으로 늘어난다
- 지터 없이 같은 간격으로 재시도해 클라이언트들이 같은 순간에 몰린다
- 과부하 오류에도 다른 오류와 똑같이 재시도한다
- 이미 응답 시간이 지난 요청을 하위 서비스가 계속 처리한다
- 멱등하지 않은 요청을 자동 재시도한다
references:
- title: 'Amazon Builders'' Library: Timeouts, retries, and backoff with jitter'
  url: https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/
- title: 'AWS SDKs and Tools Reference Guide: Retry behavior (standard mode retry quota)'
  url: https://docs.aws.amazon.com/sdkref/latest/guide/feature-retry-behavior.html
- title: 'Google SRE Book: Handling Overload (client-side adaptive throttling, retry budgets)'
  url: https://sre.google/sre-book/handling-overload/
- title: 'Google SRE Book: Addressing Cascading Failures (deadline propagation)'
  url: https://sre.google/sre-book/addressing-cascading-failures/
- title: 'gRPC docs: Deadlines (propagation converts the deadline to a timeout)'
  url: https://grpc.io/docs/guides/deadlines/
- title: 'RFC 9110: HTTP Semantics (9.2.2 Idempotent Methods, 10.2.3 Retry-After)'
  url: https://www.rfc-editor.org/rfc/rfc9110
rubric:
  mustHave:
  - 재시도 증폭의 계산과 단일 계층 재시도
  - 재시도 예산·클라이언트 측 스로틀링
  criteria:
  - id: c1
    desc: 다단계 재시도의 증폭을 계산하고(3^5 = 243) 재시도를 한 계층으로 모으는 이유를 설명한다
    points: 2
    probeKo: "DB 가 느려졌을 때 DB 에 실제로 들어온 요청 수는 어떻게 변했을까요? 숫자로 설명해 주세요."
  - id: c2
    desc: 지터를 넣은 상한 있는 지수 백오프와 시도 횟수 제한을 설명한다
    points: 2
    probeKo: "한 번 실패한 뒤 다시 시도할 때 간격과 횟수는 어떻게 정하겠습니까?"
  - id: c3
    desc: 재시도 예산(요청당 시도 횟수, 클라이언트별 재시도 비율)과 그 효과를 설명한다
    points: 2
    probeKo: "재시도가 전체 부하에서 차지하는 양은 어떻게 제한하겠습니까?"
  - id: c4
    desc: 클라이언트 측 적응형 스로틀링이나 재시도 토큰 버킷, 서킷 브레이커의 트레이드오프를 설명한다
    points: 2
    probeKo: "백엔드가 이미 과부하일 때 클라이언트 쪽에서 요청 자체를 줄이는 방법은 무엇이 있고, 각각의 장단점은 무엇인가요?"
  - id: c5
    desc: 데드라인 전파(호출별 타임아웃을 남은 시간 안으로, 만료 작업 취소)와 멱등성 조건을 말한다
    points: 2
    probeKo: "타임아웃은 각 단계에서 어떻게 정하고, 재시도해도 안전하려면 어떤 조건이 필요한가요?"
  modelAnswerKo: '재시도하는 호출 경계 다섯 곳이 각각 최대 3번 시도한다면, DB 가 실패하기 시작할 때 각 계층의 시도가 곱해져 DB 로 가는 요청이 최대 3^5 = 243배가 됩니다. Amazon Builders'' Library 가 드는 예이고, 이 정도면 DB 가 회복하기 어렵습니다. 그래서 재시도는 한 계층에서만 하고 나머지 계층은 실패를 그대로 올려보냅니다. 재시도할 때는 지수 백오프에 상한을 두고 지터를 더해 클라이언트들이 같은 순간에 몰리지 않게 하며, 시도 횟수에 상한을 둡니다. 재시도 예산도 둡니다. Google SRE 책은 요청당 최대 3번 시도에 더해, 클라이언트마다 재시도 요청이 전체의 10% 미만일 때만 재시도하게 합니다. 요청당 상한만 있으면 백엔드가 대부분을 거절할 때 요청이 거의 3배로 늘지만, 10% 예산을 더하면 일반적으로 약 1.1배로 줄어듭니다. Amazon Builders'' Library 는 AWS SDK 가 2016년부터 재시도를 로컬 토큰 버킷으로 제한한다고 설명하고, 현재 AWS SDK 문서의 standard 모드는 재시도마다 토큰을 빼고 성공하면 채우며 토큰이 떨어지면 재시도 없이 바로 오류를 돌려줍니다. 서킷 브레이커는 오류율이 높을 때 호출을 끊지만, 켜고 끄는 모드 전환이 시험하기 어렵고 복구를 늦출 수 있다는 지적이 있습니다. Google SRE 책이 설명하는 클라이언트 측 적응형 스로틀링은 최근 2분 동안 애플리케이션이 시도한 요청 수(로컬 거절 포함)와 백엔드가 받아들인 수를 세고, 시도한 수가 받아들인 수의 K 배(예: 2)를 넘으면 max(0, (requests − K × accepts) / (requests + 1)) 확률로 요청을 로컬에서 거절해 백엔드가 거절에 쓰는 자원까지 아낍니다. 마지막으로 최상단에서 정한 데드라인 하나를 요청 트리 전체가 공유하도록 하위 호출에 남은 시간으로 전파하고, 연결 수립을 포함한 각 호출의 타임아웃을 남은 시간 안으로 두며, 시간이 지난 요청과 하위
    작업은 처리하지 않고 취소합니다. 결제처럼 부수 효과가 있는 요청은 멱등 키를 지원할 때만 자동 재시도합니다.'
followUps:
- id: io-sd-q11-f1
  order: 1
  promptMd: 데드라인 전파는 어떻게 동작하나요? 프런트엔드가 10초 데드라인을 받고 2초를 쓴 뒤 API 를 호출하면 API 에 남는 시간은 얼마인가요?
  hintKo: 단계마다 새 타임아웃을 정하지 않고, 최상단 데드라인에서 이미 쓴 시간을 뺀 남은 시간을 넘깁니다.
  rubricKeywords:
  - 최상단에서 정한 절대 데드라인을 모든 하위 호출이 공유
  - 프런트엔드→API 는 10 − 2 = 8초
  - API 가 3초 쓰고 서비스 A 를 부르면 5초
  - 호출별 타임아웃은 남은 시간 안으로
  - 남은 시간이 부족하면 하위 호출을 하지 않고, 만료된 작업은 취소
  modelAnswerKo: 데드라인 전파는 최상단에서 정한 데드라인을 요청 트리 전체가 같은 절대 시각으로 공유하는 방식입니다(Google SRE 책). gRPC 는 서버끼리 시계가 맞지 않을 수 있어 데드라인 시각을 그대로 보내지 않고, 이미 지난 시간을 뺀 타임아웃으로 바꿔 넘깁니다. 프런트엔드가 10초 데드라인으로 요청을 받아 2초를 쓴 뒤 API 를 부르면 API 에는 8초가 남은 데드라인이 전달되고, API 가 3초를 쓰고 서비스 A 를 부르면 서비스 A 에는 5초가 남습니다. 각 호출의 타임아웃도 남은 시간 안으로 둡니다. 각 서버는 일을 시작하기 전에 남은 시간이 충분한지 확인하고, 이미 지났으면 처리하지 않으며 진행 중인 하위 호출도 취소해, 아무도 기다리지 않는 일에 자원을 쓰지 않습니다.
  maxScore: 10
- id: io-sd-q11-f2
  order: 2
  promptMd: '과부하 오류(예: 503, 할당량 초과)를 받았을 때 클라이언트는 언제 재시도하고 언제 바로 포기해야 하나요?'
  hintKo: 과부하가 일부 서버의 문제인지 전체의 문제인지 구분해 보세요.
  rubricKeywords:
  - 일부 서버만 과부하(부하 분산 불균형) → 다른 서버로 재시도하면 성공 가능
  - 대부분이 과부하 → 재시도는 부하만 늘림, 실패를 위로 올림
  - 재시도 횟수를 요청 메타데이터에 실어 서버가 판단
  - 재시도 예산이 바닥나면 포기
  - Retry-After 가 있으면 존중
  modelAnswerKo: Google SRE 책은 두 경우를 나눕니다. 일부 서버만 비싼 요청을 받아 잠깐 과부하인 경우라면 다른 서버에는 여유가 있으므로 재시도가 성공할 가능성이 큽니다. 반대로 데이터센터의 대부분이 과부하라면 재시도는 부하만 늘리므로 실패를 호출자에게 그대로 올려야 합니다. 클라이언트는 이를 직접 알기 어려우므로, 재시도 횟수를 요청 메타데이터에 담아 보내고 서버가 최근 받은 요청들의 재시도 횟수 분포를 보고 전체 과부하인지 판단해 '재시도하지 말라' 는 오류를 돌려주게 할 수 있습니다. 재시도 예산이 바닥났을 때도 포기하고, 서버가 Retry-After 를 주면 그 시점을 지키되 남은 데드라인과 재시도 예산 안에서만 재시도합니다.
  maxScore: 10
- id: io-sd-q11-f3
  order: 3
  promptMd: Google SRE 책의 클라이언트 측 적응형 스로틀링(requests 가 K × accepts 를 넘으면 로컬 거절)에서 K 를 2 에서 1.1 로 낮추면 무엇이 달라지나요?
  hintKo: K 는 받아들여진 요청 대비 얼마나 더 보내도 되는지를 정합니다.
  rubricKeywords:
  - K 가 작을수록 더 일찍, 더 공격적으로 로컬 거절
  - K = 1.1 이면 백엔드는 받아들인 10건당 약 1건만 거절
  - 백엔드가 거절에 쓰는 자원 감소
  - 대신 백엔드 상태가 클라이언트에 늦게 전파됨(회복을 늦게 알아챔)
  - Google 은 보통 K = 2 선호, 중요도(criticality)별로 통계를 따로 둠
  modelAnswerKo: Google SRE 책의 적응형 스로틀링에서 K 는 백엔드가 받아들인 요청 수(accepts) 대비 애플리케이션이 시도할 수 있는 요청 수(requests)의 배수입니다. K 를 낮추면 스로틀링이 더 공격적으로 동작해, requests 가 accepts 의 1.1배만 넘어도 로컬 거절을 시작합니다. 책은 K = 1.1 이면 백엔드가 받아들인 10건당 거절하는 요청이 1건 정도뿐이라고 설명합니다. 거절 처리에도 비용이 드는 백엔드라면 그만큼 자원을 아낍니다. 대신 백엔드까지 가는 요청이 줄어 백엔드 상태가 클라이언트에 늦게 전파되므로, 백엔드가 거절을 멈춰도 모든 클라이언트가 이를 알아채기까지 더 오래 걸립니다. 그래서 Google 은 보통 K = 2 를 선호합니다. 중요한 요청을 보호하는 방법은 K 를 바꾸는 것이 아니라, 요청마다 중요도(criticality)를 붙여 과부하된 백엔드가 낮은 중요도부터 거절하고 적응형 스로틀링도 중요도별로 통계를 따로 두는 것입니다.
  maxScore: 10
---

## 문제

사용자 요청이 클라이언트 앱 → 프런트엔드 → API → 서비스 A → 서비스 B → DB 로 이어집니다. DB 를 뺀 다섯 곳은 각각 다음 단계 호출이 실패하면 최대 3번까지 시도합니다. DB 가 부하로 느려지자 전체 서비스가 멈췄습니다. 재시도가 장애를 어떻게 키웠는지 설명하고, 재시도·타임아웃·클라이언트 측 제한을 다시 설계하세요.

## 해설

**재시도 증폭**: 재시도하는 호출 경계 다섯 곳이 각각 최대 3번 시도하면 DB 로 가는 요청이 3 → 9 → … → 3^5 = 243배까지 늘어난다(Amazon Builders' Library 의 5단계 예). 경계가 넷이면 3^4 = 81배다. 과부하된 DB 는 이 부하로 회복할 수 없다. 재시도는 한 계층에서만 하고 나머지 계층은 실패를 그대로 올린다.

**백오프와 상한**: 지수 백오프에 상한을 두고, 상한에 걸린 클라이언트들이 같은 간격으로 몰리지 않도록 지터를 더한다. 시도 횟수 자체를 제한하고, 실패는 상위에서 일찍 처리한다.

**재시도 예산** (Google SRE, Handling Overload)
| 예산 | 효과 |
|---|---|
| 요청당 최대 3번 시도 | 백엔드가 대부분을 거절하면 요청이 3배 가까이 늘 수 있음 |
| + 클라이언트별 재시도 비율 10% 미만 | 일반적으로 약 1.1배로 억제 |
| 재시도 횟수를 메타데이터로 전달 | 서버가 분포를 보고 전체 과부하면 '재시도하지 말라' 고 응답 |

**로컬 제한**
- 재시도 토큰 버킷: Builders' Library 는 AWS SDK 가 2016년에 넣은 토큰 버킷을 "토큰이 있는 동안 재시도하고 떨어지면 정해진 속도로만" 으로 설명한다. 현재 AWS SDK 문서의 standard 모드는 재시도마다 토큰을 빼고 성공 응답에 채우며, 토큰이 떨어지면 재시도 없이 바로 오류를 돌려준다(빠른 실패). 정상 상태에서는 할당량이 차 있어 영향이 없다.
- 서킷 브레이커: 오류율이 기준을 넘으면 호출을 끊는다. 모드 전환이 시험하기 어렵고 복구를 늦출 수 있다(Builders' Library).
- 적응형 스로틀링(Google SRE): 최근 2분간 requests(애플리케이션이 시도한 수, 로컬 거절 포함)와 accepts(백엔드가 받아들인 수)를 세고, requests 가 K × accepts(예: K = 2)를 넘으면 확률 max(0, (requests − K × accepts) / (requests + 1)) 로 로컬에서 거절한다. 거절된 요청은 네트워크에 나가지 않아 백엔드가 거절에 쓰는 자원도 아낀다. 이 시스템은 요청 중요도(criticality)별로 통계를 따로 둔다.

**데드라인 전파** (Google SRE, Addressing Cascading Failures): 최상단에서 정한 절대 데드라인을 하위 호출이 공유한다. 프런트엔드가 10초 데드라인에서 2초를 쓰고 API 를 부르면 API 는 8초. 호출별 타임아웃(연결 수립 포함)은 남은 시간 안으로 두고, 시간이 지난 요청과 하위 작업은 취소한다. gRPC 는 서버 간 시계 차이를 피하려고 데드라인을 이미 지난 시간을 뺀 타임아웃으로 바꿔 넘긴다(gRPC 문서).

**멱등성**: 부수 효과가 있는 API 는 멱등성을 제공할 때만 안전하게 재시도할 수 있다(Builders' Library). HTTP 에서는 PUT, DELETE 와 안전한 메서드가 멱등 메서드다(RFC 9110 9.2.2). 503 과 함께 오는 Retry-After 는 다시 요청하기 전에 기다릴 시간을 알린다(RFC 9110 10.2.3).
