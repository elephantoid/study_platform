---
id: io-sd-q02
topicId: system-design
sourceId: interview-original
type: open
difficulty: advanced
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
  - 'Gemini(gemini-4-carbon high) 2회: 1차 P1 지적(출처 보강·필드 간 모순·누락 전제) 반영, 2차 VERDICT correct·새 P0/P1 없음'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 9건(XFetch 부호, 추정 분모 혼용, write-through 최신성, Kafka EOS·read_committed 범위, SQS 가시성, 파티션 순서·증설) 반영, 2차에서 새로 생긴 사실 오류 5건 반영'
  - '기각: 제품 버전별 기능(Kafka Share Groups 등) 추가 제안은 1차 출처로 확인하지 않아 넣지 않음. 원문 복제 의심 문장 없음(두 리뷰어 공통)'
  at: '2026-12-31'
scopeRefs:
- sd-lb
- sd-observability
coreAnswerKo: 빼는 서버는 등록을 해제해 새 요청 배정을 멈추고, 해제가 반영된 뒤 SIGTERM을 받아 진행 중 요청을 마치고 종료한다. 새 서버는 초기화 후 헬스 체크를 통과하면 넣고 필요하면 slow start로 몫을 늘린다. 헬스 체크는 공용 DB까지 보지 않는다. 모두 비정상이면 ALB는 fail open으로 전체에 보내므로 경보·롤백으로 대응한다.
pitfalls:
- 프로세스를 바로 죽여 진행 중인 요청이 실패한다
- 프로세스가 떴다는 것과 요청을 받을 준비가 됐다는 것을 구분하지 않는다
- 헬스 체크가 DB 같은 공용 의존성을 검사해 의존성 장애 때 모든 대상이 한꺼번에 빠진다
- '모든 대상이 비정상일 때 로드 밸런서가 어떻게 동작하는지(예: ALB 의 fail open)를 모른다'
references:
- title: 'AWS ALB: Edit target group attributes (routing algorithm, deregistration delay, slow start)'
  url: https://docs.aws.amazon.com/elasticloadbalancing/latest/application/edit-target-group-attributes.html
- title: 'AWS ALB: Health checks for target groups'
  url: https://docs.aws.amazon.com/elasticloadbalancing/latest/application/target-group-health-checks.html
- title: 'Amazon Builders'' Library: Implementing health checks'
  url: https://aws.amazon.com/builders-library/implementing-health-checks/
- title: 'Google SRE Book: Addressing Cascading Failures'
  url: https://sre.google/sre-book/addressing-cascading-failures/
- title: 'Google SRE Book: Handling Overload (per-request and per-client retry budgets)'
  url: https://sre.google/sre-book/handling-overload/
rubric:
  mustHave:
  - 연결 드레이닝
  - 로컬 상태 체크와 의존성 체크의 구분
  criteria:
  - id: c1
    desc: '빼는 서버: 등록 해제(새 요청 배정 중단) → 진행 중 요청 완료 대기 → 정상 종료 순서와 시간 맞추기'
    points: 3
    probeKo: "교체로 내려가는 서버에서는 어떤 순서로 무엇을 해야 진행 중인 요청이 끊기지 않나요?"
  - id: c2
    desc: '넣는 서버: 초기화 완료 후 헬스 체크 통과 시 투입, slow start 같은 점진적 증가와 그 적용 조건'
    points: 3
    probeKo: "새로 올라온 서버에는 언제부터, 어떤 방식으로 트래픽을 보내겠습니까?"
  - id: c3
    desc: 헬스 체크가 무엇을 검사할지의 트레이드오프와 공용 의존성 검사의 동시 실패 위험
    points: 2
    probeKo: "헬스 체크는 무엇까지 검사하게 하겠습니까? 그 선택의 위험은 무엇인가요?"
  - id: c4
    desc: 모든 대상이 비정상일 때 동작(fail open 등)과 그때의 대응(경보·부하 차단·롤백)
    points: 2
    probeKo: "모든 대상이 동시에 비정상으로 판정되면 로드 밸런서는 어떻게 동작하고, 운영자는 무엇을 하겠습니까?"
  modelAnswerKo: 서버를 빼기 전에 로드 밸런서에서 등록을 해제하면 그 대상에 새 요청을 배정하지 않고, 등록 해제 지연 시간 동안 이미 받은 요청이 끝나기를 기다립니다. AWS ALB 의 기본값은 300초이고, 진행 중 요청과 활성 연결이 모두 없으면 기다리지 않고 바로 끝납니다. 등록 해제가 로드 밸런서에 반영되기까지 몇 초가 걸릴 수 있으므로, 오케스트레이터에서는 종료 직전 훅에 짧은 대기를 둬서 반영된 뒤에 SIGTERM 이 가게 합니다. 애플리케이션은 SIGTERM 을 받으면 새 연결과 새 요청을 받지 않고 진행 중 요청을 마친 뒤 종료하며, 종료 유예 시간은 반영 대기와 보호하려는 가장 긴 요청 시간을 합친 것보다 길게 잡습니다. 새 서버는 프로세스가 떴다고 바로 넣지 않고 설정 로드, 커넥션 풀, 캐시 적재가 끝나 헬스 체크가 통과한 뒤 넣습니다. 콜드 캐시가 문제라면 ALB 의 slow start 를 켜서 정해진 시간 동안 받는 몫을 선형으로 늘립니다. 이 기능은 라운드 로빈 알고리즘에서만 쓸 수 있고, slow start 상태가 아닌 정상 대상이 하나 이상 있을 때만 적용됩니다. 헬스 체크가 DB 같은 공용 의존성까지 검사하면 DB 가 잠깐 느려질 때 모든 서버가 동시에 빠져 전체 장애가 되므로, 로드 밸런서용 체크는 자기 서버의 초기화 상태와 로컬 자원만 보고 의존성 상태는 별도 모니터링으로 봅니다. 그래도 모든 대상이 동시에 비정상이 되면 ALB 는 fail open 으로 등록된 모든 대상에 다시 보냅니다. 헬스 체크 자체가 틀렸을 때 서비스를 지키려는 설계입니다. 이 상황은 경보로 바로 알리고 부하 차단이나 직전 배포 롤백으로 대응합니다.
followUps:
- id: io-sd-q02-f1
  order: 1
  promptMd: 등록 해제 지연을 몇 초로 정하겠습니까? 너무 길거나 짧으면 어떤 문제가 생기나요?
  hintKo: 보호하려는 가장 긴 요청과 배포 속도를 함께 보세요.
  rubricKeywords:
  - 보호할 요청의 최대 처리 시간 기준
  - 너무 짧으면 진행 중 요청 실패
  - 너무 길면 끝나지 않는 연결 때문에 배포·축소가 느림
  - 긴 작업은 비동기로 떼어 냄
  modelAnswerKo: 보호하려는 요청 중 가장 오래 걸리는 정상 요청의 처리 시간보다 조금 길게 잡습니다. p99.9 같은 분위수로 잡는다면 그보다 긴 요청은 끊길 수 있다는 위험을 받아들이는 것입니다. 너무 짧으면 진행 중이던 요청이 중간에 끊겨 사용자 오류가 납니다. 너무 길면 오래 걸리는 요청이 남아 있을 때 서버가 빠지는 데 오래 걸려 롤아웃과 축소가 느려집니다. 몇 분씩 걸리는 요청이 섞여 있다면 드레이닝 시간을 늘리기보다 그런 작업을 큐 기반 비동기 처리로 옮기는 것이 근본적인 해결입니다.
  maxScore: 10
- id: io-sd-q02-f2
  order: 2
  promptMd: 새 버전 배포 직후 헬스 체크는 통과하는데 오류율이 오릅니다. 무엇으로 막겠습니까?
  hintKo: 헬스 체크가 보지 못하는 것과 배포 방식을 생각해 보세요.
  rubricKeywords:
  - 헬스 체크는 기능 정확성을 보지 않음
  - 카나리 배포로 일부 트래픽만
  - 오류율·지연과 대표 기능 검사·결과 품질 지표 비교
  - 기준 초과 시 자동 롤백
  - 점진적 비율 증가
  modelAnswerKo: 로드 밸런서 헬스 체크는 서버가 요청을 받을 수 있는지만 보므로 특정 기능이 틀린 결과를 내는 것은 잡지 못합니다. 그래서 카나리 배포로 새 버전에 일부 트래픽만 보내고, 그 그룹의 오류율과 지연을 기존 버전과 비교합니다. 정상 응답 코드로 틀린 결과를 내는 경우를 잡으려면 대표 기능을 실행하는 합성 검사나 결과 품질 지표도 함께 봅니다. 기준을 넘으면 자동으로 롤백하고, 괜찮으면 비율을 단계적으로 늘립니다.
  maxScore: 10
- id: io-sd-q02-f3
  order: 3
  promptMd: DB 가 느려져 서버들이 요청을 처리하지 못하고 쌓입니다. 로드 밸런서·게이트웨이와 서버에서 연쇄 장애를 어떻게 막나요?
  hintKo: 더 많이 재시도하는 것이 해결책인지 생각해 보세요.
  rubricKeywords:
  - 처리 못 할 요청은 빨리 거절(부하 차단)
  - 서버의 동시성·대기열 상한
  - 게이트웨이·LB 단의 요청 제한
  - 재시도는 지수 백오프와 지터, 재시도 예산
  - 타임아웃과 데드라인 전파
  modelAnswerKo: 요청을 계속 받아 쌓아 두면 메모리와 스레드가 고갈되어 서버가 죽고, 남은 서버에 부하가 몰려 연쇄 장애가 납니다. 서버마다 동시 처리 수와 대기열 길이에 상한을 두고 넘으면 빠르게 거절하는 부하 차단을 하고, 게이트웨이나 로드 밸런서 앞단에서는 요청 비율 제한으로 유입 자체를 줄입니다. 클라이언트 재시도는 지수 백오프에 지터를 더하고 전체 재시도 비율에 예산을 둬서 재시도가 부하를 키우지 않게 합니다. 요청마다 데드라인을 전파해 이미 시간이 지난 요청은 처리하지 않습니다. Google SRE 책의 과부하 처리 장(요청당 최대 3회, 클라이언트별 재시도 비율 10% 이하 예시)과 연쇄 장애 장이 이 방법들을 정리합니다.
  maxScore: 10
---

## 문제

로드 밸런서 뒤의 서버를 배포로 교체합니다. 진행 중인 요청이 끊기지 않고, 새로 들어온 서버가 준비되기 전에 요청이 몰리지 않게 하려면 로드 밸런서와 서버에서 무엇을 설정해야 하나요? 헬스 체크를 어떻게 설계할지, 모든 대상이 동시에 비정상으로 판정되면 어떤 일이 생기는지도 말하세요.

## 해설

**빼는 쪽: 연결 드레이닝과 정상 종료**
- 로드 밸런서에서 등록을 해제하면 그 대상에 새 요청을 배정하지 않는다. AWS ALB 는 등록 해제 지연(deregistration delay, 기본 300초) 동안 진행 중 요청이 끝나기를 기다리고, 진행 중 요청과 활성 연결이 모두 없으면 바로 끝낸다.
- 등록 해제가 로드 밸런서에 반영되기 전에 서버가 수신을 멈추면 그 사이 들어온 요청이 연결 거부나 502 로 실패한다. 그래서 종료 직전 훅에서 반영을 기다린 뒤 SIGTERM 을 보낸다.
- 애플리케이션은 SIGTERM 을 받으면 새 요청 수신을 멈추고 진행 중 요청을 마친 뒤 종료한다. 종료 유예 시간은 반영 대기와 보호할 요청의 최대 처리 시간을 합친 것보다 길게 잡는다.

**넣는 쪽: 준비 확인과 웜업**
- 프로세스 기동과 요청 처리 준비(설정 로드, 커넥션 풀, 캐시 적재)는 다르다. 초기화가 끝나야 헬스 체크가 통과하게 만들고, 통과한 뒤 투입한다.
- AWS ALB 는 기본적으로 새 대상이 초기 헬스 체크를 통과하면 바로 전체 몫을 받는다. slow start 를 켜면 정해진 시간 동안 받는 몫을 선형으로 늘린다. slow start 는 최소 진행 요청·가중 무작위 알고리즘과 함께 쓸 수 없고, slow start 상태가 아닌 정상 대상이 하나 이상 있을 때만 적용된다.

**헬스 체크가 무엇을 볼까** (Amazon Builders' Library 의 분류)

| 종류 | 검사 | 장점 | 위험 |
|---|---|---|---|
| 생존 확인(liveness) | 프로세스가 연결에 응답하는가 | 단순 | 고장 난 서버도 통과 |
| 로컬 상태 확인 | 초기화 완료, 디스크·로컬 자원 등 다른 서버와 공유하지 않는 것 | 여러 서버가 동시에 실패할 가능성이 낮음 | 의존성 장애는 못 잡음 |
| 의존성 확인 | DB·캐시 등 공용 시스템과 통신 | 실제로 일을 할 수 있는지 반영 | 공용 의존성 하나가 느려지면 모든 대상이 동시에 빠짐 |

로드 밸런서용은 로컬 상태 확인까지로 두고, 의존성 상태는 모니터링·경보·기능별 차단으로 다룬다. 오케스트레이터를 쓴다면 초기화 완료 여부는 트래픽 투입만 제어하는 준비 확인(readiness)에 두고, 실패하면 프로세스를 재시작하는 생존 확인(liveness)과 분리해 느린 기동 중 재시작이 반복되지 않게 한다.

**모두 비정상일 때**: AWS ALB 는 대상 그룹에 비정상 대상만 등록돼 있으면 상태와 관계없이 그 대상 모두에 요청을 보낸다(fail open). 모두가 정말 죽었다면 어차피 실패하고, 헬스 체크가 잘못된 경우라면 서비스를 지킨다. 이런 상황은 보통 배포 실수나 연쇄 장애의 신호이므로 대상 상태 경보로 바로 알리고, 롤백이나 부하 차단, 재시도 예산, 지수 백오프와 지터로 부하가 스스로 커지지 않게 한다(Google SRE, Addressing Cascading Failures).
