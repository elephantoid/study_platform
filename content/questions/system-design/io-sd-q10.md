---
id: io-sd-q10
topicId: system-design
sourceId: interview-original
type: open
difficulty: advanced
roles:
- mle
- rs
reviewTarget:
  cardId: io-sd-c04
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
- sd-queue
coreAnswerKo: 소비자가 2시간 멈추면 초당 1,000건 유입에서 720만 건이 쌓이고, 여력이 초당 200건이면 큐가 비기까지 10시간, 복구 직후 메시지도 약 100분을 기다린다. 소비자를 늘리되 하위 시스템 한도를 확인하고, 새 메시지를 먼저 처리하도록 오래된 메시지를 별도 큐로 빼며, 폭주한 테넌트를 격리한다. 배포는 셀 단위 카나리로 해 나빠지면 되돌리고, 큐 깊이보다 메시지 나이로 경보한다.
pitfalls:
- 큐가 있으니 장애가 나도 나중에 처리하면 된다고 보고 백로그 해소 시간을 계산하지 않는다
- 백로그를 순서대로만 처리해 장애가 끝난 뒤에도 새 메시지가 몇 시간씩 늦는다
- 소비자만 늘려 하위 DB·외부 API 를 과부하로 만든다
- 큐 깊이만 보고 경보해, 깊이가 작아도 메시지가 오래 머무는 상황을 놓친다
- 테넌트 하나의 폭주가 공유 큐 전체를 막게 둔다
references:
- title: 'Amazon Builders'' Library: Avoiding insurmountable queue backlogs'
  url: https://aws.amazon.com/builders-library/avoiding-insurmountable-queue-backlogs/
- title: 'AWS Well-Architected Reliability Pillar REL05-BP04: Fail fast and limit queues'
  url: https://docs.aws.amazon.com/wellarchitected/latest/reliability-pillar/rel_mitigate_interaction_failure_fail_fast.html
- title: 'AWS Well-Architected Reliability Pillar REL10-BP03: Use bulkhead architectures to limit scope of impact (cells)'
  url: https://docs.aws.amazon.com/wellarchitected/latest/reliability-pillar/rel_fault_isolation_use_bulkhead.html
- title: 'Google SRE Workbook: Canarying Releases'
  url: https://sre.google/workbook/canarying-releases/
- title: Mitzenmacher, The Power of Two Choices in Randomized Load Balancing (IEEE TPDS 12(10), 2001)
  url: https://www.eecs.harvard.edu/~michaelm/postscripts/tpds2001.pdf
- title: 'Amazon SQS Developer Guide: CloudWatch metrics (ApproximateAgeOfOldestMessage)'
  url: https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-available-cloudwatch-metrics.html
- title: 'Amazon SQS Developer Guide: Using dead-letter queues (redrive)'
  url: https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-dead-letter-queues.html
- title: 'Amazon SQS Developer Guide: Visibility timeout (in-flight messages and quotas)'
  url: https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-visibility-timeout.html
rubric:
  mustHave:
  - 백로그 해소 시간 계산
  - 새 메시지 우선 처리와 격리
  criteria:
  - id: c1
    desc: 백로그 크기와 해소 시간을 계산하고(720만 건, 여력 초당 200건 → 10시간) 의미를 설명한다
    points: 2
    probeKo: "복구 시점의 백로그는 얼마이고, 해소하는 데 얼마나 걸리나요?"
  - id: c2
    desc: 소비자 확장과 그 한계(하위 시스템 용량)를 말한다
    points: 2
    probeKo: "해소를 앞당기려면 무엇을 하겠습니까? 그 방법의 제약은요?"
  - id: c3
    desc: 새 메시지 우선 처리(오래된 메시지를 별도 큐로)와 그때의 주문별 순서·중복·안전한 이동을 설명한다
    points: 2
    probeKo: "백로그를 처리하는 동안 새로 들어오는 메시지는 어떻게 다루겠습니까?"
  - id: c4
    desc: 테넌트 폭주에 대한 격리(큐 분리, 셔플 샤딩, 초과 트래픽 별도 큐)와 생산자 쪽 백프레셔의 적용 조건을 설명한다
    points: 2
    probeKo: "한 테넌트의 트래픽이 폭주하면 다른 테넌트를 어떻게 보호하겠습니까?"
  - id: c5
    desc: 관측(큐 쪽 메시지 나이 경보, DLQ 경보)과 배포 문제의 피해 범위 축소(셀 단위·카나리 배포, 나빠지면 중단·롤백)를 말한다
    points: 2
    probeKo: "이런 일을 더 빨리 알아차리고, 배포 문제가 나도 피해를 작게 하려면 무엇을 두겠습니까?"
  modelAnswerKo: 소비자가 2시간 멈춘 동안 초당 1,000건이 들어왔으므로 큐에는 7,200초 × 1,000 = 720만 건이 쌓였습니다. 소비자 처리량이 초당 1,200건이면 새로 들어오는 1,000건을 빼고 남는 여력이 초당 200건이라, 백로그를 비우는 데 720만 / 200 = 36,000초, 즉 10시간이 걸립니다. 순서대로 처리하면 복구 직후 들어온 메시지는 앞의 720만 건이 처리될 때까지 720만 / 1,200 = 6,000초, 약 100분을 기다리고, 큐가 빌 때까지 10시간 동안 새 메시지가 계속 늦습니다(일정한 속도 가정). 먼저 소비자를 늘려 처리량을 초당 3,000건으로 올리면 여력이 2,000건이 되어 1시간이면 따라잡지만, 소비자가 쓰는 DB 나 외부 API 가 그 부하를 견디는지 먼저 확인합니다. 다음으로 새 메시지를 먼저 처리합니다. 꺼낸 메시지의 나이를 보고 오래된 것은 백로그 큐로 옮겨 LIFO 에 가까운 효과를 내고, 백로그 큐에도 일정 처리량을 줘 결국 끝나게 합니다. 주문 이벤트는 같은 주문 안의 순서가 중요하므로 주문별 순번대로 처리하고 빠진 순번은 기다리거나 다시 받아 옵니다. 옛 이벤트를 버리는 것은 새 스냅숏이 그 내용을 모두 덮을 때뿐입니다. 옮길 때는 새 큐가 받았다고 확인한 뒤에야 원래 메시지를 지우고, 응답이 애매하면 같은 이벤트 ID 로 다시 보내 처리 쪽에서 중복을 거릅니다. 한 테넌트의 폭주가 원인이면 테넌트별 큐나, 테넌트마다 몇 개의 큐를 해시로 배정하고 가장 짧은 큐에 넣는 셔플 샤딩으로 다른 테넌트를 보호하고, 한도를 넘은 테넌트의 메시지는 별도 큐로 뺍니다. 백로그가 감당할 수 없이 커지면 생산자 쪽에서 백로그 크기에 반비례해 받는 양을 줄이는 백프레셔를 걸 수도 있지만, 주문처럼 받아 두는 것이 더 중요한 경우에는 쓰지 않습니다. 관측은 큐 깊이보다 메시지 나이를 기준으로 하되, 소비자가 멈추면 꺼낼 때 재는 지표도 멈추므로 큐 쪽의 가장 오래된 메시지 나이로도 경보합니다. 처리할
    수 없는 메시지는 DLQ 로 보내고 하나라도 쌓이면 경보합니다. 배포 문제가 다시 전체를 멈추지 않도록 소비자를 테넌트 묶음별 셀로 나눠 모든 셀에 한꺼번에 배포하지 않고, 한 셀에 먼저 카나리로 배포해 오류율이나 메시지 나이가 나빠지면 배포를 멈추고 되돌립니다(AWS Well-Architected 의 격벽·셀, Google SRE Workbook 의 카나리).
followUps:
- id: io-sd-q10-f1
  order: 1
  promptMd: 큐 경보를 큐 깊이로 걸지 메시지 나이로 걸지 고르라면 무엇을 고르고 왜인가요?
  hintKo: 깊이는 작은데 문제가 있는 경우, 깊이는 큰데 문제가 없는 경우를 떠올려 보세요.
  rubricKeywords:
  - 메시지 나이가 사용자 영향(지연)과 직결
  - 유입량이 적으면 깊이가 작아도 오래 머물 수 있음
  - 정상적인 일괄 유입은 깊이가 커도 곧 빠짐
  - 꺼낼 때 잰 나이는 큐 대기, 처리 완료 지연은 따로
  - 소비자가 멈춰도 동작하는 큐 쪽 지표(가장 오래된 메시지 나이)로 경보
  - DLQ 는 늦게 알려 주므로 보조 지표
  modelAnswerKo: 메시지 나이를 고릅니다. 사용자가 느끼는 것은 메시지가 들어와서 처리될 때까지의 지연이고, 메시지 나이가 그 지연의 큐 대기 부분입니다. 유입량이 적은 큐는 깊이가 작아도 소비자가 멈추면 메시지가 몇 시간씩 머물 수 있고, 반대로 정상적인 일괄 유입은 깊이가 크게 튀어도 곧 빠집니다. SQS 처럼 메시지가 큐에 들어온 시각을 주는 서비스라면 꺼낼 때마다 얼마나 늦었는지 지표로 남길 수 있고, 처리 완료까지의 지연도 따로 잽니다. 다만 소비자가 완전히 멈추면 꺼낼 때 재는 지표도 멈추므로, SQS 의 ApproximateAgeOfOldestMessage 처럼 큐 쪽에서 재는 가장 오래된 메시지 나이로도 경보합니다. DLQ 에 쌓이는 양도 가용성 신호지만 문제를 늦게 알려 주므로 보조 지표로 씁니다.
  maxScore: 10
- id: io-sd-q10-f2
  order: 2
  promptMd: 셔플 샤딩은 어떻게 동작하고, 테넌트마다 큐를 하나씩 두는 것보다 무엇이 나은가요?
  hintKo: 테넌트가 수천 개일 때 큐 폴링 비용을 생각해 보세요.
  rubricKeywords:
  - 테넌트별 큐는 폴링 비용이 테넌트 수만큼 커짐
  - 고정된 수의 큐를 두고 테넌트마다 소수의 큐를 해시로 배정
  - 넣을 때 배정된 큐 중 가장 짧은 큐 선택
  - 폭주한 테넌트는 자기 큐들만 막고 다른 테넌트는 피해 감
  - 조합 수 C(N, k) 로 배정이 완전히 겹칠 확률을 낮춤
  modelAnswerKo: 테넌트마다 큐를 두면 격리는 확실하지만 테넌트가 수백, 수천 개가 되면 모든 큐를 폴링하는 비용이 커집니다. 셔플 샤딩은 고정된 수의 큐를 두고 테넌트마다 그중 몇 개를 해시로 배정합니다. 메시지를 넣을 때는 배정된 큐 중 가장 짧은 큐를 고릅니다. 한 테넌트가 폭주하면 그 테넌트에 배정된 큐들만 길어지고, 같은 큐를 일부 공유하는 다른 테넌트도 배정 큐가 모두 겹치지 않는 한 나머지 큐로 피해 갈 수 있습니다. 큐 N 개 중 k 개를 배정하면 조합이 C(N, k) 가지라, 8개 중 2개면 28가지여서 무작위 배정에서 두 테넌트의 배정이 완전히 겹칠 확률은 1/28 입니다. 겹칠 확률을 줄일 뿐 없애지는 않고, 하위 DB 같은 공통 병목은 여전히 공유합니다. Amazon Builders' Library 는 AWS Lambda 가 이 방식을 쓴다고 설명합니다.
  maxScore: 10
- id: io-sd-q10-f3
  order: 3
  promptMd: 백로그가 쌓일 때 생산자 쪽을 막는 백프레셔는 언제 쓰고 언제 쓰지 않나요?
  hintKo: 요청을 거절당했을 때 생산자가 무엇을 잃는지 보세요.
  rubricKeywords:
  - 백로그 크기에 반비례해 유입 한도를 줄임
  - 실수나 폭주로 생긴 감당 못 할 백로그 방지
  - 주문처럼 받아 두는 것이 중요한 작업에는 부적합
  - 거절된 생산자가 재시도·보관할 수 있는지
  - 테넌트 단위로 적용해 다른 테넌트 보호
  modelAnswerKo: 백프레셔는 소비자가 따라갈 수 없을 만큼 백로그가 커질 때 생산자 쪽에서 받는 양을 줄이는 방법입니다. 큐 깊이를 주기적으로 재서 백로그 크기에 반비례하게 유입 한도를 낮추는 식으로 구현할 수 있고, 테넌트 단위로 걸면 폭주한 테넌트만 막습니다. 실수로 하루치 백로그를 만드는 작업을 일찍 막는 데 유용합니다. 반면 주문처럼 일단 받아 두는 것이 사업적으로 더 중요한 작업이라면 백로그가 쌓이더라도 받는 쪽을 택합니다. 거절당한 생산자가 재시도하거나 보관할 수 있는지에 따라 판단합니다.
  maxScore: 10
---

## 문제

주문 이벤트를 처리하는 소비자 서비스가 배포 문제로 2시간 동안 멈췄다가 복구됐습니다. 생산자는 그동안에도 초당 1,000건씩 큐에 넣었고, 소비자의 평소 처리량은 초당 1,200건입니다. 큐는 여러 고객사(테넌트)가 함께 씁니다. 백로그를 어떻게 해소하고, 배포 문제가 다시 생기거나 한 테넌트의 트래픽이 폭주할 때 피해를 줄이려면 무엇을 바꿀지 설계하세요.

## 해설

**백로그 계산**
- 쌓인 양: 7,200초 × 1,000건 = 720만 건.
- 여력: 1,200 − 1,000 = 초당 200건 → 720만 / 200 = 36,000초 = 10시간.
- 순서대로 처리하면 복구 직후 메시지는 앞의 720만 건 뒤에서 720만 / 1,200 = 6,000초(약 100분)를 기다리고, 큐가 빌 때까지 10시간 동안 새 메시지가 계속 늦는다. 일정한 속도와 장애 전 빈 큐를 가정한 계산이다. Amazon Builders' Library 는 가용성을 높이려던 큐가 장애 뒤 복구 시간을 크게 늘릴 수 있다고 경고한다.
- 처리량을 초당 3,000건으로 올리면 여력 2,000건 → 1시간. 단, 소비자가 쓰는 DB·외부 API 가 그 부하를 견뎌야 한다.

**새 메시지 우선**
- 오래된 메시지를 별도 큐로: 꺼낸 메시지의 나이가 기준보다 많으면 백로그 큐로 옮긴다. LIFO 에 가까운 효과. AWS Well-Architected(REL05-BP04)도 엄격한 순서가 필요 없는데 FIFO 로 처리해 백로그가 새 요청을 모두 늦추는 것을 안티패턴으로 든다. 백로그 큐에도 일정 처리량을 줘 실시간 부하가 계속돼도 끝나게 한다.
- 주문 이벤트라면: 같은 주문 안의 순서가 중요하므로 주문별 순번대로 처리하고, 빠진 순번은 기다리거나 다시 받아 온다. 늦게 온 옛 이벤트를 버리는 것은 더 새로운 스냅숏이 그 내용을 완전히 덮을 때만이다.
- 안전한 이동: 새 큐가 받았다고 확인(전송 성공 응답)한 뒤에야 원래 메시지를 확인·삭제한다. 응답이 애매하면 같은 이벤트 ID 로 다시 보내고 처리 쪽에서 중복을 거른다. 중간에 실패해도 중복은 생길 수 있지만 유실은 없다.
- 오래된 메시지 버리기: 주기적인 전체 동기화가 있는 시스템처럼 오래된 변경을 잃어도 되는 경우에만 메시지 유효 시간을 둔다.
- 지연 큐: 줄여야 할 작업은 지연 전달로 몇 분 뒤로 미뤄 새 메시지에 자원을 준다.

**테넌트 격리**
| 방법 | 내용 |
|---|---|
| 테넌트별 큐 | 확실한 격리. 테넌트가 많으면 폴링 비용이 커짐 |
| 셔플 샤딩 | 고정된 큐들 중 테넌트마다 소수를 해시로 배정하고 가장 짧은 큐에 넣음(Builders' Library 의 AWS Lambda 사례). 후보 중 짧은 쪽을 고르는 효과는 Mitzenmacher 의 power of two choices 분석과 같은 원리. 큐 N 개 중 k 개 배정이면 조합이 C(N, k) 가지라 완전히 겹칠 위험을 줄일 뿐 없애지는 않음 |
| 초과 트래픽 별도 큐 | 한도를 넘은 테넌트의 메시지를 꺼내 별도 큐로 옮김. 우선순위 큐에 가까움 |
| 테넌트별 자원 상한 | 한 테넌트가 소비자 스레드를 독점하지 못하게 함 |

**생산자 쪽 백프레셔**: 백로그 크기에 반비례해 유입 한도를 줄인다. 주문처럼 받아 두는 것이 더 중요하면 쓰지 않는다.

**배포 문제의 피해 범위 줄이기**
- 셀: 소비자를 테넌트 묶음별 큐와 소비자로 이뤄진 셀로 나눈다. AWS Well-Architected(REL10-BP03)는 셀이 나쁜 소프트웨어 업데이트 같은 장애를 한 셀로 가두고, 모든 셀에 한꺼번에 배포하는 것을 안티패턴으로 든다.
- 카나리: 한 셀에 먼저 배포해 오류율과 메시지 나이를 나머지 셀과 비교하고, 나빠지면 배포를 멈추고 되돌린다(Google SRE Workbook, Canarying Releases).

**관측과 처리 불가 메시지**
- 큐 깊이보다 메시지 나이로 경보한다(Well-Architected REL05-BP04 는 메시지 나이를 재지 않거나 DLQ 경보가 없는 것을 안티패턴으로 든다). 소비자가 멈춰도 동작하도록 큐 쪽 지표(SQS 의 ApproximateAgeOfOldestMessage 등)를 쓰고, 처리 완료 지연도 따로 잰다.
- 처리할 수 없는 메시지는 DLQ 로 보내고, 하나라도 쌓이면 경보한다. 버그를 고친 뒤 다시 처리한다(SQS 는 DLQ 재처리(redrive)를 제공).
- SQS 처럼 받은 메시지를 명시적으로 지우는 큐에서는 받고 아직 지우지 않은(in-flight) 메시지에 한도가 있다(SQS 표준 큐는 약 12만 건, 넘으면 더 받지 못함). 처리 중 예외로 지우지 못한 메시지가 이 한도를 채우지 않는지 본다.
