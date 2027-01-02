---
id: io-sd-q07
topicId: system-design
sourceId: interview-original
type: open
difficulty: advanced
roles:
- mle
- rs
reviewTarget:
  cardId: io-sd-c07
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
- sd-storage
coreAnswerKo: 주문·재고·결제 기록은 트랜잭션이 필요해 관계형 DB에, 상품 원본은 관계형 DB(속성이 제각각이면 문서 저장소)에, 이미지는 객체 저장소와 CDN에, 장바구니·세션은 TTL 있는 키-값 저장소에 둔다. 검색 색인은 아웃박스나 CDC로 맞추고 중복·역순을 처리한다. 주문이 커지면 사용자 ID로 샤딩하고 재고는 사가로 다룬다.
pitfalls:
- 모든 데이터를 한 종류의 저장소에 넣고 그 저장소의 약점을 그대로 떠안는다
- DB 쓰기와 검색 색인 갱신을 애플리케이션에서 따로 해 둘이 어긋난다(이중 쓰기)
- 재고 차감을 읽고-계산하고-쓰는 세 단계로 해 동시 주문에서 초과 판매한다
- 사용자 ID 로 샤딩한 뒤에도 공유 재고와 주문을 한 로컬 트랜잭션으로 묶을 수 있다고 가정한다
- 외부 결제를 주문 DB 트랜잭션 안에서 처리할 수 있다고 가정한다
references:
- title: 'PostgreSQL docs: Transaction isolation'
  url: https://www.postgresql.org/docs/current/transaction-iso.html
- title: 'PostgreSQL docs: Explicit locking (row-level locks)'
  url: https://www.postgresql.org/docs/current/explicit-locking.html
- title: 'AWS Prescriptive Guidance: Transactional outbox pattern'
  url: https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/transactional-outbox.html
- title: 'PostgreSQL docs: Logical decoding concepts'
  url: https://www.postgresql.org/docs/current/logicaldecoding-explanation.html
- title: 'AWS Prescriptive Guidance: Saga orchestration pattern'
  url: https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/saga-orchestration.html
- title: 'Elasticsearch reference: Index API (external versioning)'
  url: https://www.elastic.co/guide/en/elasticsearch/reference/current/docs-index_.html
- title: 'Redis docs: Key eviction (maxmemory policies)'
  url: https://redis.io/docs/latest/develop/reference/eviction/
- title: 'Redis docs: Persistence (RDB, AOF)'
  url: https://redis.io/docs/latest/operate/oss_and_stack/management/persistence/
- title: 'Amazon DynamoDB Developer Guide: Core components (partition key, sort key, secondary indexes)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/HowItWorks.CoreComponents.html
- title: 'Amazon DynamoDB Developer Guide: Read consistency (GSI reads are eventually consistent)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/HowItWorks.ReadConsistency.html
- title: 'Amazon DynamoDB Developer Guide: Write sharding (partition key suffixes)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-partition-key-sharding.html
rubric:
  mustHave:
  - 데이터별로 다른 저장소를 근거와 함께 선택
  - 검색 색인 등 파생 저장소와의 동기화
  criteria:
  - id: c1
    desc: 주문·재고·결제 기록을 트랜잭션 저장소에 두는 근거, 재고 동시성, 외부 결제의 상태 전이를 설명한다
    points: 3
    probeKo: "주문과 결제, 재고는 어디에 두겠습니까? 같은 상품을 여러 명이 동시에 살 때와, 결제사에서 결과가 오는 과정은 어떻게 처리하나요?"
  - id: c2
    desc: 상품 원본·이미지·장바구니·세션의 저장소를 근거와 함께 고른다(유실 허용 범위는 제품 요구, 세션 TTL 은 로그인 정책)
    points: 2
    probeKo: "상품 정보와 이미지, 세션, 장바구니는 각각 어디에 두고, 그 근거는 무엇인가요?"
  - id: c3
    desc: 검색 색인을 이중 쓰기 없이 맞추는 방법(아웃박스·CDC), 중복·역순 처리, 재처리·재구축, 지연 관측을 말한다
    points: 3
    probeKo: "검색에 쓰는 저장소는 주 저장소와 어떻게 맞추겠습니까? 반영이 늦거나 순서가 꼬이면요?"
  - id: c4
    desc: 샤딩 판단 근거(쓰기 처리량·인덱스 크기·보존 기간)와 파티션 키, 샤딩 뒤 재고·단건 조회 처리를 말한다
    points: 2
    probeKo: "주문이 수십억 건으로 늘면 언제, 무엇을 기준으로 나누고, 나눈 뒤 생기는 조회 문제는 어떻게 풀겠습니까?"
  modelAnswerKo: 데이터마다 접근 패턴과 정합성 요구가 달라 저장소를 나눕니다. 주문, 재고, 결제 기록은 틀리면 돈이 걸리므로 관계형 DB 에 둡니다. 재고는 '재고가 n 이상일 때만 뺀다' 는 조건부 갱신으로 초과 판매를 막고, 한 DB 일 때는 주문 생성과 같은 로컬 트랜잭션에 넣습니다. 외부 결제는 이 트랜잭션에 넣을 수 없으므로 주문을 '결제 대기' 로 만든 뒤 결과에 따라 '결제 완료' 나 '취소(재고 반환)' 로 바꾸고, 결과가 오지 않는 주문은 만료 시각이 지나면 결제사와 대사한 뒤 취소합니다. 상품 원본은 관계형 DB 에 두고, 상품군마다 속성이 크게 다르면 문서 저장소도 후보입니다. 이미지는 객체 저장소와 CDN 으로 내보내고 DB 에는 경로만 둡니다. 장바구니와 세션은 TTL 있는 키-값 저장소에 두되, 장바구니를 얼마나 잃어도 되는지는 제품 요구로, 세션 TTL 은 로그인 정책으로 정합니다. 검색 색인은 따로 둡니다. DB 와 색인에 따로 쓰면 한쪽만 실패할 때 어긋나므로, 변경과 이벤트를 같은 트랜잭션으로 아웃박스에 쓰고 재시도·체크포인트가 있는 릴레이가 반영하거나 CDC 로 변경 로그를 읽습니다. 이벤트는 다시 오거나 순서가 바뀔 수 있으므로 상품 전체 스냅샷을 버전과 함께 보내고, 색인에는 더 큰 버전일 때만 반영하는 외부 버전 조건으로 써서 중복과 역순을 함께 거르며, 색인 지연을 지표로 보고 재구축 경로를 둡니다. 주문은 행 수보다 쓰기 처리량, 인덱스 크기, 보존 기간이 한 노드를 넘을 때 '내 주문 목록' 에 맞춰 사용자 ID 로 샤딩합니다. 그러면 공유 재고는 주문과 다른 곳에 있으므로 (주문 ID, 상품 ID) 예약 기록으로 재시도에도 한 번만 적용되는 재고 예약, 주문 확정, 실패 시 예약 취소의 사가로 묶고, 주문 ID 단건 조회는 논리 샤드 번호를 담은 주문 ID 나 주문 ID→샤드 매핑으로 라우팅합니다.
followUps:
- id: io-sd-q07-f1
  order: 1
  promptMd: 아웃박스 패턴은 어떻게 동작하고, 이중 쓰기보다 무엇이 나은가요?
  hintKo: DB 쓰기와 메시지 발행이 한쪽만 성공하는 경우를 생각해 보세요.
  rubricKeywords:
  - 이중 쓰기는 한쪽만 성공해 어긋남
  - 업무 데이터와 이벤트를 같은 DB 트랜잭션에 저장
  - 재시도·체크포인트가 있는 릴레이가 발행
  - 다시 보낼 수 있으므로 소비자는 이벤트 ID 로 중복 제거
  - 발행 확인된 행만 표시, 보존 기간 뒤 정리
  modelAnswerKo: 애플리케이션이 DB 에 주문을 쓰고 이어서 메시지를 발행하면, 둘 사이에 서버가 죽거나 발행이 실패할 때 DB 에는 주문이 있는데 이벤트는 없는 상태가 됩니다. 순서를 바꿔 먼저 발행하면 DB 트랜잭션이 롤백될 때 없는 주문의 이벤트가 나갑니다. 아웃박스 패턴은 주문 행과 '주문 생성됨' 이벤트 행을 같은 DB 트랜잭션으로 저장해 둘 다 저장되거나 둘 다 안 되게 합니다. 별도 릴레이 프로세스가 아웃박스 테이블을 읽어 메시지 큐나 검색 색인에 반영하고, 발행이 확인된 행만 처리됨으로 표시합니다. 표시된 행은 정한 보존 기간 뒤 지웁니다. 릴레이가 발행 직후 표시하기 전에 죽으면 같은 이벤트를 다시 보낼 수 있으므로, 소비자는 중복을 걸러야 합니다. 트랜잭션 DB 소비자는 처리한 이벤트 ID 를 같은 트랜잭션에 기록하고, 검색 색인은 버전 조건 쓰기로 거릅니다.
  maxScore: 10
- id: io-sd-q07-f2
  order: 2
  promptMd: 주문 테이블을 사용자 ID 로 샤딩했더니 판매자 대시보드의 '오늘 내 상품 주문' 질의가 느립니다. 어떻게 하겠습니까?
  hintKo: 한 저장소 구조로 모든 질의를 빠르게 하기는 어렵습니다.
  rubricKeywords:
  - 판매자 기준 질의는 모든 샤드를 훑음
  - 판매자별 주문 항목 이벤트로 판매자 기준 파생 테이블 유지
  - 판매자 ID#버킷 + 정렬 키 주문 시각#항목 ID, 오늘 범위를 N 개 키에서 읽어 병합
  - 분석 저장소(컬럼형)로 집계
  - 지연 허용 범위 합의
  modelAnswerKo: 사용자 ID 로 나눈 구조에서 판매자 기준 질의는 모든 샤드를 훑어야 하므로 느립니다. 판매자 ID 를 키로 하는 파생 테이블이나 색인을 따로 두고, 여러 판매자 상품이 섞인 주문은 판매자별 주문 항목으로 나눈 이벤트로 갱신하면 판매자 질의도 한 파티션에서 끝납니다. 다만 주문이 아주 많은 대형 판매자는 판매자 ID 하나에 쓰기가 몰려 핫 파티션이 되므로, 판매자 ID 에 버킷 번호(0~N−1)를 붙인 파티션 키와 '주문 시각#주문 항목 ID'(고정 자릿수 UTC) 정렬 키로 하루 안에서도 쓰기를 여러 키로 나누고, 대시보드는 N 개 키에서 오늘 시간 범위만 조회해 합칩니다. 날짜만 붙이면 오늘 쓰기는 여전히 한 키에 몰립니다. 집계나 기간별 통계처럼 무거운 질의는 컬럼형 분석 저장소로 보냅니다. 파생 저장소는 몇 초에서 몇 분 늦을 수 있으므로 대시보드가 그 지연을 허용하는지 합의합니다. 결국 같은 주문 데이터를 질의별로 다른 모양의 읽기 모델로 유지하는 설계입니다.
  maxScore: 10
- id: io-sd-q07-f3
  order: 3
  promptMd: '장바구니를 메모리 기반 키-값 저장소(예: Redis)에만 두면 어떤 위험이 있고, 어떻게 완화하나요?'
  hintKo: 저장소가 재시작되거나 항목이 축출되면 무엇을 잃는지 보세요.
  rubricKeywords:
  - 재시작·노드 장애 유실은 영속화(AOF·RDB)·복제로 줄이되 유실 창은 남음
  - 메모리 한계 축출은 복제·영속화로 못 막음(삭제가 복제본에도 반영)
  - 캐시와 인스턴스 분리, 용량 관리, 축출 정책(noeviction·volatile-ttl)
  - 로그인 사용자 장바구니는 영속 저장소에도 저장
  - 유실 허용 범위·TTL 은 제품 요구
  modelAnswerKo: 메모리 기반 키-값 저장소는 노드 재시작·장애나 메모리 한계(maxmemory)에 따른 축출로 장바구니를 잃을 수 있습니다. 재시작과 노드 장애로 인한 유실은 영속화(AOF·RDB)와 복제로 줄이지만, 비동기 복제와 디스크 동기화 주기만큼의 유실 창은 남습니다. 메모리 축출은 다릅니다. 축출은 주 노드에서 일어나고 그 삭제가 복제본에도 반영되므로 복제나 영속화로 막을 수 없고, 일반 캐시와 인스턴스를 분리하고 용량을 관리하며 축출 정책(noeviction 이나 만료가 걸린 키 중 남은 TTL 이 짧은 것부터 고르는 volatile-ttl)을 골라 완화합니다. 유실 비용이 큰 로그인 사용자의 장바구니는 영속 DB 에도 함께 저장해 인메모리 유실이나 만료 뒤에도 복구되게 합니다. 장바구니를 잃는 것이 구매 전환에 얼마나 영향을 주는지는 제품 판단이므로, 그 비용에 맞춰 영속화 수준과 TTL 길이를 정합니다.
  maxScore: 10
---

## 문제

전자상거래 서비스의 저장소를 설계하세요. 데이터는 주문·결제, 상품 재고, 상품 정보와 검색, 상품 이미지, 장바구니, 로그인 세션입니다. 각 데이터를 어디에 둘지 근거와 함께 정하고, 저장소 간 데이터를 어떻게 맞출지, 주문이 수십억 건으로 늘면 어떻게 나눌지 설명하세요.

## 해설

| 데이터 | 저장소 | 근거 |
|---|---|---|
| 주문, 재고, 결제 기록 | 관계형 DB | 여러 행을 함께 바꾸는 트랜잭션, 제약 조건, 정합성이 중요 |
| 상품 정보(원본) | 관계형 DB 또는 문서 저장소 | 속성이 상품군마다 크게 다르면 문서 모델도 후보 |
| 상품 검색 | 검색 엔진 색인(파생) | 전문 검색, 필터, 정렬 |
| 상품 이미지 | 객체 저장소 + CDN | 큰 파일, 읽기 위주. DB 에는 경로만 |
| 장바구니, 세션 | TTL 있는 키-값 저장소 | 키 하나로 읽고 쓰기. 유실 허용 범위는 제품 요구, 세션 TTL 은 로그인 정책으로 결정 |

**재고 동시성**: 읽고-계산하고-쓰면 동시 주문 두 건이 같은 재고를 본다. 조건부 갱신(`UPDATE ... SET stock = stock - n WHERE id = ? AND stock >= n`)으로 한 문장에 판정과 차감을 하고, 갱신된 행 수로 성공을 판단한다. 한 DB 라면 주문 생성과 같은 로컬 트랜잭션에 넣고, 한 주문에서 여러 상품을 차감하면 상품 ID 순서로 갱신해 동시 주문 사이의 교착을 피한다. 더 높은 격리 수준을 쓰면 직렬화 실패에 대한 재시도를 준비한다(PostgreSQL 문서).

**외부 결제**: 결제사 호출은 DB 트랜잭션에 들어가지 않는다. 주문을 '결제 대기' 로 만들고, 결제 결과에 따라 '결제 완료' 또는 '취소(재고 반환)' 로 상태를 바꾼다. 결제 창을 닫거나 웹훅이 사라지면 실패 통보가 오지 않으므로, '결제 대기' 주문에 만료 시각을 두고 정리 작업이 결제사 상태를 먼저 확인한 뒤 취소한다. 재고 반환은 `WHERE id = ? AND status = '결제 대기'` 같은 조건부 상태 전이와 같은 트랜잭션에서 해, 웹훅과 정리 작업이 겹쳐도 한 번만 반환한다.

**파생 저장소 동기화**: 애플리케이션이 DB 와 검색 색인에 각각 쓰는 이중 쓰기는 한쪽만 성공할 때 어긋난다.
- 아웃박스: 업무 데이터와 변경 이벤트를 같은 DB 트랜잭션에 쓰고, 재시도와 체크포인트를 갖춘 릴레이가 읽어 반영한다(AWS Prescriptive Guidance).
- CDC: DB 변경 로그(PostgreSQL 이라면 논리 디코딩)를 읽어 반영한다.
- 릴레이나 CDC 소비자는 같은 이벤트를 다시 보내거나 순서를 바꿔 보낼 수 있다. 옛 버전을 버리려면 이벤트에 부분 변경분이 아니라 상품 전체 스냅샷(삭제도 버전 포함)을 담거나 원본 현재 행을 다시 읽어야, 일부 필드 변경이 사라지지 않는다.
- 검색 색인처럼 여러 레코드에 걸친 트랜잭션이 없는 저장소는 전체 문서를 외부 버전 조건(예: Elasticsearch `version_type=external`, 새 버전이 더 클 때만 반영)으로 써서 중복과 역순을 문서 단위로 거른다. 트랜잭션 DB 소비자라면 처리한 이벤트 ID 를 같은 트랜잭션의 인박스 테이블에 기록한다.
- 실패한 이벤트는 재처리하고, 색인이 망가지면 원본에서 재구축한다. 색인 지연은 보장값이 아니라 합의한 목표로 두고 지표로 관측한다.

**주문 파티셔닝**
- 판단 근거: 행 수만이 아니라 쓰기 처리량, 인덱스 크기, 보존 기간이 한 노드를 넘는지 본다.
- 가장 흔한 질의('내 주문 목록')에 맞춰 사용자 ID 로 나눈다. 관계형 샤딩이면 샤드 안의 인덱스만으로는 주문 ID 가 어느 샤드에 있는지 알 수 없으므로, 주문 ID 에 논리 샤드 번호를 넣거나 주문 ID→샤드 매핑을 둔다. 물리 샤드 번호를 넣으면 재샤딩 때 바뀌지 않는 주문 ID 와 어긋나므로, 논리→물리 매핑은 작은 디렉터리로 따로 관리한다.
- 사가로 재고를 분리한 뒤 주문 저장소를 DynamoDB 로 가져간다면, 파티션 키 = 사용자 ID, 정렬 키 = `고정 자릿수 UTC 시각#주문 ID` 로 같은 시각 주문의 기본 키 충돌을 피하고 최신순은 역순 조회한다. 주문 ID 는 따로 유일하게 생성하고(예: UUID), 단건 조회는 주문 ID 를 키로 하는 GSI 를 Query 한다(GSI 읽기는 최종 일관).
- 공유 재고는 사용자별로 나뉜 주문과 같은 샤드에 있지 않다. 재고 예약 → 주문 확정 → 실패 시 예약 취소의 사가로 다룬다(AWS Prescriptive Guidance, Saga). 재고 DB 에 (주문 ID, 상품 ID) 예약 기록(예약·확정·해제 상태)을 두면 예약과 보상 단계가 재시도돼도 한 번만 적용되고, 예약에도 만료 시각을 둔다.
- 판매자 기준 질의나 집계는 별도 읽기 모델(파생 테이블, 분석 저장소)로 돌린다.
