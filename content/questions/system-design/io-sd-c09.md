---
id: io-sd-c09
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
  - 'Gemini(gemini-4-carbon high) 2회: 1차에서 c10·c12 correct, 나머지 6장 needs-fix. 반영 내용은 서로 다른 RPC 의 데드라인 전파, DNS 남은 TTL·serve-stale, 가중치 라우팅 단서, 큐 적체 해소 시간과 FIFO 대기 구분 등. 2차는 8장 모두 VERDICT correct'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 7건(TTL 하한 표현, CloudFront 최소 TTL 이 개인화 응답을 캐시하는 문제, 적체 10시간과 새 메시지 대기 구분, 적응형 스로틀링의 requests 계수, DETACH 는 데이터를 남김, S3 만료는 비동기, DynamoDB TTL 은 보통 며칠 안)과 P1 반영. 2차 FIXED·PARTIAL 세부 보강'
  - 출처는 공식 문서(RFC 1035·6891·9110·9111·9745, Route 53·CloudFront·S3·SQS·DynamoDB·PostgreSQL·gRPC 문서, Google SRE 책, Mitzenmacher 2001 논문) 기준. 확인되지 않은 벤더 동작 주장은 넣지 않음
  at: '2027-01-01'
scopeRefs:
- sd-lb
coreAnswerKo: DNS 로드 밸런싱은 이름 하나에 여러 주소를 돌려주거나(라운드 로빈) 사용자 위치나 대상 상태에 따라 다른 주소를 돌려줘 연결 전에 트래픽을 나눈다. 권한 서버는 사용자 대신 리졸버 IP 를 보고, 재귀 리졸버가 TTL 동안 응답을 캐시하며 권한 서버는 그 캐시를 지울 수 없어 변경이 늦게 퍼지고, 리졸버 하나 뒤의 사용자 수도 모른다. 그래서 지역 선택 같은 거친 분산에 쓰고 그 뒤에 VIP·L4/L7 로드 밸런서를 둔다.
pitfalls:
- DNS 레코드를 바꾸면 모든 사용자에게 곧바로 반영된다고 생각한다
- 권한 서버가 보는 IP 가 사용자 IP 라고 가정한다 (실제로는 재귀 리졸버의 IP)
- TTL 을 아주 짧게 두면 비용이 없다고 생각한다 (조회 증가, 해석 지연)
- DNS 라운드 로빈만으로 서버 상태에 따른 세밀한 분산을 하려 한다
references:
- title: 'Google SRE Book: Load Balancing at the Frontend (DNS, VIP)'
  url: https://sre.google/sre-book/load-balancing-frontend/
- title: 'Amazon Route 53 Developer Guide: Choosing a routing policy'
  url: https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/routing-policy.html
- title: 'Amazon Route 53 Developer Guide: Simple routing (multiple values are not health checked)'
  url: https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/routing-policy-simple.html
- title: 'Amazon Route 53 Developer Guide: Health checks and DNS failover'
  url: https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/dns-failover.html
- title: 'Amazon Route 53 Developer Guide: How Route 53 chooses records when health checking is configured'
  url: https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/health-checks-how-route-53-chooses-records.html
- title: 'RFC 1035: Domain Names - Implementation and Specification (TTL, 512-byte UDP messages)'
  url: https://www.rfc-editor.org/rfc/rfc1035
- title: 'RFC 6891: Extension Mechanisms for DNS (EDNS(0)) (requestor''s UDP payload size)'
  url: https://www.rfc-editor.org/rfc/rfc6891
- title: 'RFC 7871: Client Subnet in DNS Queries (EDNS Client Subnet)'
  url: https://www.rfc-editor.org/rfc/rfc7871
- title: 'RFC 8767: Serving Stale Data to Improve DNS Resiliency'
  url: https://www.rfc-editor.org/rfc/rfc8767
rubric:
  mustHave:
  - DNS 기반 분산의 동작
  - 캐싱·리졸버로 인한 한계와 다음 계층의 필요
  criteria:
  - id: c1
    desc: 라운드 로빈과 지역·지연·가중치·장애 조치 기반 응답 등 DNS 분산 방식을 설명한다
    points: 3
    probeKo: "DNS가 여러 서버 중 어디를 알려 줄지 정하는 방식들을 하나씩 설명해 주시겠어요?"
  - id: c2
    desc: 재귀 리졸버의 영향(사용자 위치를 모름, 캐시, 한 응답이 많은 사용자에게 감)을 설명한다
    points: 3
    probeKo: "사용자와 권한 있는 DNS 서버 사이에 재귀 리졸버가 끼면 분산 결과가 어떻게 달라지나요?"
  - id: c3
    desc: TTL 의 트레이드오프와 상태 확인 기반 장애 조치의 한계를 설명한다
    points: 2
    probeKo: "TTL을 짧게 잡을 때와 길게 잡을 때 각각 무엇을 얻고 잃나요? 장애 조치 쪽에서는 어떤 한계가 남나요?"
  - id: c4
    desc: DNS 뒤에 VIP·L4/L7 로드 밸런서를 두는 계층 구조를 말한다
    points: 2
    probeKo: "그 한계 때문에 DNS 뒤에는 어떤 구성 요소들을 어떤 순서로 두나요?"
  modelAnswerKo: DNS 로드 밸런싱은 사용자가 연결을 시작하기 전에, 이름을 주소로 바꾸는 단계에서 트래픽을 나눕니다. 가장 단순한 라운드 로빈은 한 이름에 여러 A 레코드를 돌려주고 클라이언트가 그중 하나를 고르게 합니다. 응답은 고르게 나뉘어도 리졸버 캐시와 클라이언트의 주소 선택 때문에 실제 트래픽 비율은 치우칠 수 있습니다. 더 나아가 권한 서버가 질의를 보낸 쪽 위치에 가까운 데이터센터 주소, 지연이 가장 낮은 리전, 가중치에 따른 주소를 돌려주거나, 상태 확인에 실패한 대상을 빼는 장애 조치를 합니다. Amazon Route 53 은 단순, 장애 조치, 지리, 지연, 가중치, 다중 응답 같은 라우팅 정책을 제공하고, 단순 라우팅의 여러 주소는 상태 확인을 하지 않습니다. 하지만 사용자는 권한 서버와 직접 이야기하지 않고 중간의 재귀 리졸버를 거칩니다. 그래서 권한 서버가 보는 IP 는 사용자가 아니라 리졸버의 것이고, 리졸버가 EDNS0 Client Subnet 확장(RFC 7871)으로 사용자 서브넷 정보를 함께 보낼 때만 이를 보완할 수 있습니다. 리졸버는 응답을 TTL 동안 캐시해 같은 답을 많은 사용자에게 주므로, 응답 하나가 사용자 한 명에게 갈지 수천 명에게 갈지 알기 어렵습니다. 권한 서버는 리졸버 캐시를 지울 수 없어, 이미 캐시된 옛 응답은 남은 TTL 동안 계속 쓰입니다. TTL 을 짧게 하면 장애 조치는 빨라지지만 권한 서버 조회와 해석 지연이 늘고, TTL 을 줄여도 옛 응답을 이미 캐시한 리졸버는 옛 TTL 이 남은 동안 그대로 씁니다. 리졸버가 질의에서 EDNS0(RFC 6891)로 더 큰 수신 가능 UDP 크기를 알리지 않으면 응답은 512바이트로 제한되고, 넘으면 잘림(TC) 표시를 받은 리졸버가 TCP 로 다시 묻습니다. 응답 크기에 한계가 있어 DNS 응답만으로 큰 서버군을 고르게 나누기는 어렵습니다. 그래서 DNS 는 리전 선택 같은 거친 분산에 쓰고, 그 뒤에 가상 IP(VIP)를 받는 L4 로드 밸런서와
    L7 로드 밸런서로 세밀하게 나눕니다.
followUps:
- id: io-sd-c09-f1
  order: 1
  promptMd: 장애 조치용 DNS 레코드의 TTL 을 300초에서 30초로 줄이려 합니다. 얻는 것과 잃는 것은 무엇인가요?
  hintKo: 리졸버 캐시가 하는 일을 생각해 보세요.
  rubricKeywords:
  - 장애 시 새 주소로 바뀌는 시간이 짧아짐
  - 권한 서버 질의 증가(비용·부하)
  - 캐시 미스가 늘어 해석 지연이 사용자 지연에 더해짐
  - 이미 캐시된 응답은 옛 TTL 이 남을 때까지 유지 → 미리 낮춰 두기
  - 갱신 실패 시의 serve-stale·별도 캐시·기존 연결로 실제 전환은 더 늦을 수 있음
  modelAnswerKo: TTL 을 줄이면 장애 조치 때 리졸버 캐시가 더 빨리 만료되어 사용자가 새 주소로 더 빨리 옮겨 갑니다. 대신 리졸버가 권한 서버에 더 자주 묻기 때문에 질의량과 비용이 늘고, 캐시 미스가 늘어 일부 요청은 이름 해석 시간만큼 느려집니다. 또 TTL 을 낮춰도, 아직 캐시가 없는 리졸버는 다음 조회부터 새 값을 받지만 옛 응답을 이미 캐시한 리졸버는 바꾸기 전의 TTL 이 남은 동안 그대로 씁니다. 그래서 계획된 이전 전에는 옛 TTL 이상 앞서 TTL 을 낮춰 둡니다. TTL 이 끝났는데 권한 서버에서 새로 받아 오지 못할 때 만료된 응답을 계속 쓰는 리졸버(serve-stale, RFC 8767), 애플리케이션이나 운영체제 쪽 캐시, 이미 맺은 연결 때문에 실제 전환은 TTL 보다 늦을 수도 있습니다.
  maxScore: 10
- id: io-sd-c09-f2
  order: 2
  promptMd: DNS 로드 밸런싱만으로 충분하지 않은 이유는 무엇이고, 그 뒤에 어떤 계층을 두나요?
  hintKo: DNS 가 알 수 없는 것과 바꿀 수 없는 것을 정리해 보세요.
  rubricKeywords:
  - 리졸버 캐시로 변경이 늦고 되돌릴 수 없음
  - 서버별 실시간 부하를 반영 못 함
  - 응답 크기 제한으로 주소 수 제한
  - VIP 를 받는 L4(네트워크) 로드 밸런서
  - L7 로드 밸런서·프록시로 요청 단위 분산
  modelAnswerKo: DNS 는 리졸버 캐시 때문에 변경이 늦게 퍼지고 이미 나간 응답을 되돌릴 수 없으며, 서버 한 대 한 대의 실시간 부하를 반영하기 어렵습니다. 응답 크기에도 한계가 있어, 리졸버가 질의에서 EDNS0 로 더 큰 크기를 알리지 않으면 512바이트를 넘는 응답은 잘리고 TCP 로 다시 물어야 합니다. 그래서 Google SRE 책은 DNS 를 첫 단계로 쓰고, 그 뒤에 여러 장비가 공유하는 가상 IP 를 두는 구성을 설명합니다. 가상 IP 로 들어온 패킷은 네트워크 로드 밸런서가 뒤의 서버로 나누고, 다시 L7 로드 밸런서나 프록시가 요청 단위로 상태와 부하를 보고 나눕니다. 서버를 추가하거나 빼도 사용자에게 보이는 주소는 바뀌지 않습니다.
  maxScore: 10
- id: io-sd-c09-f3
  order: 3
  promptMd: 권한 DNS 서버가 사용자에게 가장 가까운 데이터센터를 고르기 어려운 이유와 보완책은 무엇인가요?
  hintKo: 질의를 실제로 보내는 주체가 누구인지 보세요.
  rubricKeywords:
  - 질의는 사용자가 아니라 재귀 리졸버가 보냄
  - 리졸버 위치와 사용자 위치가 다를 수 있음(대형 ISP·공용 리졸버)
  - EDNS0 Client Subnet 으로 사용자 서브넷 전달
  - 리졸버별 사용자 규모·분포 추정
  - 선택한 데이터센터의 용량·상태도 고려
  modelAnswerKo: 권한 서버에 질의를 보내는 것은 사용자가 아니라 재귀 리졸버라서, 권한 서버는 리졸버의 IP 만 봅니다. 큰 ISP 가 한 데이터센터에서 전국의 리졸버를 운영하거나 사용자가 공용 리졸버를 쓰면, 리졸버 위치와 사용자 위치가 크게 다를 수 있습니다. EDNS0 Client Subnet 확장(RFC 7871)은 리졸버가 사용자 서브넷 정보를 질의에 담아 보내게 해, 리졸버가 이를 지원하고 실제로 보낼 때 권한 서버가 사용자 기준으로 답할 수 있게 합니다. Google 은 여기에 더해 리졸버마다 뒤에 있는 사용자 규모와 지리적 분포를 추정하고, 가까움뿐 아니라 선택한 데이터센터의 남은 용량과 상태까지 보고 응답을 고른다고 설명합니다.
  maxScore: 10
---

## 문제

DNS 를 이용한 로드 밸런싱(라운드 로빈, 지역·지연·가중치 기반 응답, 상태 확인 기반 장애 조치)이 어떻게 동작하는지 설명하고, 재귀 리졸버와 TTL 캐싱 때문에 생기는 한계(TTL 을 정할 때의 트레이드오프 포함)를 말하세요. 그 한계 때문에 DNS 뒤에 어떤 계층을 두는지도 설명하세요.

## 해설

**방식**
| 방식 | 동작 |
|---|---|
| 라운드 로빈 | 한 이름에 여러 A/AAAA 레코드를 돌려주고 클라이언트가 고름. 응답은 고르게 나뉘어도 캐시와 클라이언트 선택 때문에 실제 트래픽은 치우칠 수 있음 |
| 지리 기반 | 질의 출처의 위치(국가·대륙 등)에 따라 정한 주소를 돌려줌 |
| 지연 기반 | 측정한 네트워크 지연이 가장 낮은 리전의 주소를 돌려줌 |
| 가중치 | 레코드별 가중치 비율로 DNS 응답을 나눔. 리졸버 캐시 때문에 실제 요청 비율은 응답 비율과 다를 수 있음(점진적 이전에 유용) |
| 장애 조치 | Route 53 장애 조치 정책은 기본(primary)이 정상이면 기본을, 기본이 비정상이고 보조가 정상이면 보조를, 둘 다 비정상이면 기본을 돌려줌. Route 53 은 같은 이름·유형·정책의 레코드 그룹에서 비정상 레코드를 건너뛰고 다시 고르며(문서의 예는 가중치), 그룹에 정상 레코드가 하나도 없으면 모두 정상으로 보고 고름 |

Amazon Route 53 은 단순, 장애 조치, 지리, 지리 근접, 지연, 가중치, 다중 응답 등 라우팅 정책을 제공한다. 단순 라우팅의 여러 주소는 상태 확인을 하지 않으므로, 상태 확인과 묶어 DNS 장애 조치를 하려면 다른 정책을 쓴다(여러 정상 주소를 무작위로 주려면 최대 8개를 돌려주는 다중 응답).

**재귀 리졸버의 영향** (Google SRE, Load Balancing at the Frontend)
- 권한 서버가 보는 IP 는 사용자가 아니라 리졸버의 것이다. 리졸버가 EDNS0 Client Subnet(RFC 7871)으로 사용자 서브넷 정보를 보낼 때만 보완된다.
- 리졸버는 응답을 TTL 동안 캐시하고 많은 사용자에게 같은 답을 준다. 응답 하나의 영향 범위를 알기 어렵다.
- 권한 서버는 리졸버 캐시를 지울 수 없다. 이미 캐시된 옛 응답은 남은 TTL 동안 계속 쓰인다. 캐시가 없던 리졸버는 다음 조회부터 새 레코드를 받지만, 옛 응답을 캐시한 리졸버는 바꾸기 전 TTL 이 남은 동안 그대로 쓴다. 그래서 TTL 을 줄이는 변경이 모든 리졸버에 퍼지는 데 최대 옛 TTL 만큼 걸린다.

**TTL 트레이드오프**: 짧으면 장애 조치가 빠르지만 권한 서버 질의와 해석 지연이 늘고, 길면 그 반대다. TTL 이 끝났는데 권한 서버에서 새로 받아 오지 못할 때 만료된 응답을 계속 쓰는 리졸버(serve-stale, RFC 8767), 애플리케이션·운영체제의 별도 캐시, 기존 연결 때문에 실제 전환은 TTL 보다 늦을 수 있다.

**응답 크기**: EDNS0 를 쓰지 않는 전통적인 UDP DNS 응답은 512바이트로 제한되고(RFC 1035), 넘으면 잘림 표시 뒤 TCP 로 다시 묻는다. 리졸버는 질의에 넣는 EDNS0 OPT 레코드로 받을 수 있는 더 큰 UDP 크기를 알릴 수 있지만(RFC 6891), 응답 크기에는 여전히 한계가 있어 DNS 응답만으로 큰 서버군을 고르게 나누기는 어렵다.

**계층 구조**: DNS 로 리전·데이터센터를 고르고, 그 뒤에 여러 장비가 공유하는 가상 IP(VIP)와 네트워크(L4) 로드 밸런서, 다시 L7 로드 밸런서·프록시를 둬 요청 단위로 상태와 부하를 보고 나눈다.
