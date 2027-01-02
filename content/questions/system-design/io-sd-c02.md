---
id: io-sd-c02
topicId: system-design
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- rs
reviewTarget:
  cardId: io-sd-c01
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
  - 'Gemini(gemini-4-carbon high) 2회: 1차 P1 지적(출처 보강·필드 간 모순·누락 전제) 반영, 2차 VERDICT correct·새 P0/P1 없음'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 9건(XFetch 부호, 추정 분모 혼용, write-through 최신성, Kafka EOS·read_committed 범위, SQS 가시성, 파티션 순서·증설) 반영, 2차에서 새로 생긴 사실 오류 5건 반영'
  - '기각: 제품 버전별 기능(Kafka Share Groups 등) 추가 제안은 1차 출처로 확인하지 않아 넣지 않음. 원문 복제 의심 문장 없음(두 리뷰어 공통)'
  at: '2026-12-31'
scopeRefs:
- sd-lb
coreAnswerKo: L4 로드 밸런서는 IP 주소와 TCP·UDP 포트 같은 연결·흐름 정보로 대상을 고르고 내용을 해석하지 않아 가볍다. L7은 HTTP 경로·헤더를 보고 요청 단위로 라우팅해 경로별 분기나 헤더 조작을 할 수 있지만 요청마다 해석 비용이 든다. 분산은 라운드 로빈, 최소 진행 요청, 해시 등으로 하고 헬스 체크로 비정상 대상을 빼며, 로드 밸런서도 다중화한다.
pitfalls:
- 라운드 로빈이 요청마다 처리 비용이 다른 상황에서도 고르게 분산한다고 생각한다
- L4 는 연결·흐름 단위라 HTTP/2·gRPC 처럼 오래 유지되는 연결에서 부하가 한쪽에 쏠릴 수 있다는 점을 놓친다
- hash(key) % N 으로 대상을 고르면 서버 수가 바뀔 때 대부분의 키가 재배치된다는 점(일관 해싱으로 완화)을 놓친다
- 로드 밸런서 자체가 단일 장애점이 될 수 있다는 점을 빠뜨린다
references:
- title: 'AWS: How Elastic Load Balancing works (routing algorithms)'
  url: https://docs.aws.amazon.com/elasticloadbalancing/latest/userguide/how-elastic-load-balancing-works.html
- title: 'AWS ALB: Edit target group attributes (routing algorithm, deregistration delay, slow start)'
  url: https://docs.aws.amazon.com/elasticloadbalancing/latest/application/edit-target-group-attributes.html
- title: 'AWS ALB: Health checks for target groups'
  url: https://docs.aws.amazon.com/elasticloadbalancing/latest/application/target-group-health-checks.html
- title: 'AWS NLB: Listeners for your Network Load Balancers (TCP, TLS, UDP)'
  url: https://docs.aws.amazon.com/elasticloadbalancing/latest/network/load-balancer-listeners.html
- title: 'gRPC blog: gRPC Load Balancing (L3/L4 vs L7, client-side)'
  url: https://grpc.io/blog/grpc-load-balancing/
rubric:
  mustHave:
  - L4 와 L7 의 판단 근거(연결·흐름 대 요청)
  - 헬스 체크
  criteria:
  - id: c1
    desc: L4 와 L7 이 무엇을 보고 분산하는지, 각각의 장단점을 설명한다
    points: 4
    probeKo: "L4 방식과 L7 방식은 어떤 정보를 근거로 서버를 고르고, 각각 어떤 점이 좋고 나쁜가요?"
  - id: c2
    desc: 분산 알고리즘 2개 이상과 각각이 맞는 상황을 설명한다
    points: 3
    probeKo: "분산 알고리즘을 두 가지 이상 들고, 각각 언제 쓰면 좋은지 말씀해 주시겠어요?"
  - id: c3
    desc: 헬스 체크와 로드 밸런서 이중화를 언급한다
    points: 3
    probeKo: "서버 하나가 죽으면 로드 밸런서는 그걸 어떻게 알고, 로드 밸런서 자체가 죽으면 어떻게 되나요?"
  modelAnswerKo: L4 로드 밸런서는 IP 주소와 TCP·UDP 포트 같은 연결·흐름 정보로 대상을 고르고, 한 연결의 패킷을 그대로 한 대상에 전달합니다. 내용을 해석하지 않아 가볍고 HTTP 가 아닌 프로토콜에도 쓸 수 있습니다. L7 은 클라이언트 연결을 종료한 뒤 백엔드와 별도 연결을 맺는 프록시로, HTTP 경로나 헤더, 쿠키를 보고 요청 단위로 라우팅하므로 경로별로 다른 서비스로 보내거나 헤더를 조작할 수 있지만 요청마다 해석 비용이 듭니다. 분산 방식은 요청 비용이 비슷하면 단순한 라운드 로빈, 처리 시간이 들쑥날쑥하면 처리 중인 요청이 적은 곳으로 보내는 최소 진행 요청, 같은 사용자를 같은 서버에 보내야 하면 키 해시를 씁니다. 해시는 서버 수가 바뀌어도 재배치가 적은 일관 해싱으로 합니다. 헬스 체크로 비정상 대상을 빼고, 로드 밸런서 자체도 여러 대로 이중화합니다.
followUps:
- id: io-sd-c02-f1
  order: 1
  promptMd: 요청마다 처리 시간이 수 ms 에서 수 초까지 들쑥날쑥합니다. 어떤 분산 방식을 쓰겠습니까?
  hintKo: 대상 서버가 지금 얼마나 바쁜지를 반영하는 방식을 생각해 보세요.
  rubricKeywords:
  - 라운드 로빈은 느린 요청이 쌓인 서버에도 계속 보냄
  - 최소 진행 요청
  - 최소 연결은 HTTP/2 다중화·유휴 연결 때문에 작업량과 다를 수 있음
  - 무작위 두 곳 중 덜 바쁜 곳(power of two choices)
  modelAnswerKo: 라운드 로빈은 서버가 얼마나 바쁜지 보지 않으므로 느린 요청이 몰린 서버에도 같은 몫을 계속 보내 지연이 커집니다. 처리 중인 요청 수가 가장 적은 서버로 보내는 최소 진행 요청 방식이 맞고, AWS ALB 도 대상 그룹 라우팅 알고리즘으로 이를 제공합니다. 최소 연결 방식은 HTTP/2 처럼 연결 하나에 여러 요청이 섞이거나 유휴 연결이 많으면 실제 작업량과 달라질 수 있습니다. 로드 밸런서가 여러 대라 모든 서버의 최신 부하를 매번 알기 어렵다면, 무작위로 두 서버를 골라 덜 바쁜 쪽에 보내는 방식으로 정보 수집 부담을 줄이면서 쏠림을 크게 줄일 수 있습니다.
  maxScore: 10
- id: io-sd-c02-f2
  order: 2
  promptMd: gRPC 서비스를 L4 로드 밸런서 뒤에 두었더니 일부 서버만 바쁩니다. 원인과 해결책은?
  hintKo: L4 가 분산하는 단위가 무엇인지 떠올려 보세요.
  rubricKeywords:
  - L4 는 연결 단위 분산
  - HTTP/2 는 연결 하나에 많은 요청을 다중화
  - 새로 추가된 서버는 새 연결이 생겨야 일을 받음
  - L7 은 새 RPC 를 분산(진행 중 스트림은 그대로)
  - 클라이언트 측 분산·연결 최대 수명
  modelAnswerKo: L4 는 연결 단위로 분산하는데 gRPC 는 HTTP/2 연결 하나를 오래 유지하며 그 안에서 많은 RPC 를 보냅니다. 그래서 처음 연결을 맺은 서버에 요청이 계속 몰리고, 나중에 추가된 서버는 새 연결이 생기기 전까지 일을 받지 못합니다. HTTP/2 를 이해하는 L7 로드 밸런서를 쓰면 새 RPC 를 요청 단위로 나눌 수 있습니다. 이미 시작된 스트리밍 RPC 는 그 백엔드에 남습니다. gRPC 블로그도 연결마다 RPC 부하가 크게 다르면 L7 분산을 권합니다. 또는 클라이언트가 여러 서버에 연결을 열어 직접 분산하거나, 연결의 최대 수명을 두어 주기적으로 다시 연결하게 합니다.
  maxScore: 10
- id: io-sd-c02-f3
  order: 3
  promptMd: 세션 고정(sticky session)은 언제 쓰고, 어떤 문제가 있나요?
  hintKo: 서버에 상태가 있을 때와 그 서버가 사라질 때를 생각해 보세요.
  rubricKeywords:
  - 서버 메모리에 세션 상태가 있을 때
  - 부하 불균형
  - 서버 장애·배포 시 세션 유실
  - 서버를 늘려도 고정된 사용자는 쿠키가 만료될 때까지 옮겨 가지 않음
  - 상태를 외부 저장소로 빼서 상태 없는 서버로
  modelAnswerKo: 세션 고정은 로그인 세션이나 장바구니처럼 상태가 특정 서버 메모리에 있을 때 같은 사용자를 같은 서버로 보내려고 씁니다. 하지만 사용자마다 사용량이 달라 부하가 고르게 나뉘지 않고, 그 서버가 죽거나 배포로 내려가면 메모리의 세션이 사라집니다. 서버를 늘려도 이미 고정된 사용자는 고정 쿠키가 만료되거나 대상이 비정상이 되기 전까지 옮겨 가지 않습니다. 그래서 보통은 세션을 Redis 같은 외부 저장소나 서명된 토큰에 두어 서버를 상태 없이 만들고, 세션 고정은 꼭 필요할 때만 씁니다.
  maxScore: 10
---

## 문제

L4 로드 밸런서와 L7 로드 밸런서의 차이를 설명하고, 대표적인 분산 알고리즘과 헬스 체크의 역할, 로드 밸런서 자체의 가용성을 어떻게 확보하는지 말하세요.

## 해설

| | L4 | L7 |
|---|---|---|
| 보는 정보 | IP 주소, TCP·UDP 포트 등 연결·흐름 정보 | HTTP 메서드·경로·헤더·쿠키 |
| 연결 | 한 클라이언트 연결을 그대로 한 대상에 전달 | 클라이언트 연결을 종료하고 백엔드와 별도 연결 |
| 분산 단위 | 연결(UDP 는 흐름) | 요청 |
| 할 수 있는 일 | 가벼운 전달, HTTP 가 아닌 프로토콜 | 경로별 라우팅, 헤더 조작, 요청 단위 분산 |
| 비용 | 내용을 해석하지 않아 같은 조건이면 대개 낮음 | 요청마다 해석하므로 상대적으로 높음(제품·기능 구성에 따라 다름) |

TLS 종료는 L7 의 전유물이 아니다. 제품에 따라 L4 계열(예: AWS NLB 의 TLS 리스너)도 TLS 를 종료할 수 있다.

AWS 의 예: Network Load Balancer 는 TCP 트래픽에 대해 프로토콜, 출발지·목적지 IP·포트, TCP 시퀀스 번호로 계산한 흐름 해시로 대상을 고르고, 한 연결은 수명 동안 한 대상으로 간다. Application Load Balancer 는 대상 그룹 수준에서 라운드 로빈이 기본이며 최소 진행 요청(least outstanding requests)과 가중 무작위를 고를 수 있다.

**분산 알고리즘**
- 라운드 로빈: 차례로 보낸다. 요청 비용이 비슷할 때 단순하고 좋다.
- 최소 진행 요청·최소 연결: 지금 덜 바쁜 곳으로 보낸다. 처리 시간이 들쑥날쑥할 때 낫다. 연결 수는 HTTP/2 다중화 때문에 작업량과 다를 수 있다.
- 해시(출발지 IP, 사용자 키): 같은 클라이언트를 같은 서버로 보낸다. `hash(key) % N` 은 서버 수가 바뀌면 대부분의 키가 재배치되므로 일관 해싱을 쓴다.

**헬스 체크와 이중화**: 로드 밸런서는 주기적으로 대상에 요청을 보내 연속 실패 횟수가 임계값(AWS ALB 의 UnhealthyThresholdCount)에 이르면 그 대상에 보내지 않고, 연속 성공 횟수가 임계값(HealthyThresholdCount)에 이르면 다시 넣는다. 새로 등록한 대상은 초기 헬스 체크를 통과해야 요청을 받는다. 모든 대상이 비정상일 때의 예외 동작은 io-sd-q02 에서 다룬다. 로드 밸런서 자체도 단일 장애점이 되지 않게 여러 대(여러 가용 영역)로 둔다.
