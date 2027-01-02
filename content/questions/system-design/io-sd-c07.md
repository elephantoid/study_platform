---
id: io-sd-c07
topicId: system-design
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- rs
reviewTarget:
  cardId: io-sd-c03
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
coreAnswerKo: 저장소는 접근 패턴, 트랜잭션·일관성 요구, 규모, 데이터 크기로 고른다. 관계형 DB는 조인·트랜잭션이 강점이나 쓰기를 여러 노드로 나누는 샤딩 부담이 크다. DynamoDB·Cassandra 같은 NoSQL은 질의에 맞춘 파티션 키로 수평 확장하나 조인이 없고 키가 아닌 질의·트랜잭션이 제한된다. 객체 저장소는 대용량·저비용이나 키 단위 API라 큰 파일만 두고 메타데이터는 DB에 둔다.
pitfalls:
- NoSQL 이 무조건 더 확장성이 좋다고 보고 트랜잭션·조인 요구를 무시한다
- DynamoDB·Cassandra 를 관계형처럼 정규화해 설계한 뒤 필요한 질의를 못 한다
- 이미지·동영상 같은 큰 파일을 DB 에 넣는다
- 접근 패턴을 정하기 전에 저장소부터 고른다
references:
- title: 'Amazon DynamoDB Developer Guide: NoSQL design (access patterns first)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-general-nosql-design.html
- title: 'Amazon DynamoDB Developer Guide: Core components (partition key, sort key, secondary indexes)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/HowItWorks.CoreComponents.html
- title: 'Amazon DynamoDB API Reference: TransactWriteItems (up to 100 actions)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/APIReference/API_TransactWriteItems.html
- title: 'Amazon DynamoDB Developer Guide: Read consistency (GSI reads are eventually consistent)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/HowItWorks.ReadConsistency.html
- title: 'Amazon DynamoDB Developer Guide: Using sort keys (string sort order)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-sort-keys.html
- title: 'Amazon DynamoDB Developer Guide: Storing large items and attributes (Amazon S3)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-use-s3-too.html
- title: 'Apache Cassandra docs: Data modeling introduction (query-driven)'
  url: https://cassandra.apache.org/doc/latest/cassandra/developing/data-modeling/intro.html
- title: 'Amazon S3 User Guide: What is Amazon S3 (data consistency model)'
  url: https://docs.aws.amazon.com/AmazonS3/latest/userguide/Welcome.html
- title: 'PostgreSQL docs: Transaction isolation'
  url: https://www.postgresql.org/docs/current/transaction-iso.html
- title: 'PostgreSQL docs: Explicit locking (row-level locks)'
  url: https://www.postgresql.org/docs/current/explicit-locking.html
rubric:
  mustHave:
  - 접근 패턴 기준 선택
  - 관계형과 NoSQL 의 설계 방식 차이
  criteria:
  - id: c1
    desc: 선택 기준(접근 패턴, 트랜잭션·일관성, 규모, 데이터 크기·형태)을 제시한다
    points: 3
    probeKo: "저장소를 고를 때 무엇부터 따져 보겠습니까? 기준을 구체적으로 들어 주세요."
  - id: c2
    desc: 관계형 DB 의 강점(정규화, 조인, 트랜잭션)과 한계(애플리케이션 샤딩의 부담)를 설명한다
    points: 2
    probeKo: "관계형 DB는 어떤 점이 강하고, 어디서 한계에 부딪히나요?"
  - id: c3
    desc: NoSQL 의 질의 우선 설계와 파티션 키 기반 확장, 한계(서버 측 조인 없음, 비키 질의 비용, 트랜잭션 범위)를 설명한다
    points: 3
    probeKo: "키-값이나 와이드 컬럼 저장소는 데이터 모델을 어떻게 설계하고, 어떻게 확장되며, 무엇이 어려운가요?"
  - id: c4
    desc: 객체 저장소의 강점(대용량·저비용)과 한계(키 단위 API 라 필드 갱신·조건 질의·여러 객체 트랜잭션 없음), 큰 파일은 객체 저장소에·메타데이터는 DB 에 두는 이유를 설명한다
    points: 2
    probeKo: "객체 저장소는 무엇에 강하고 무엇이 안 되나요? 큰 파일을 다루는 서비스라면 어떤 구성을 쓰겠습니까?"
  modelAnswerKo: 저장소는 이름보다 데이터를 어떻게 읽고 쓰는지, 즉 접근 패턴과 트랜잭션·일관성 요구, 규모, 데이터 크기로 고릅니다. 관계형 DB 는 데이터를 정규화해 저장하고 필요할 때 조인으로 조합하므로, 접근 패턴을 미리 다 몰라도 나중에 새 질의를 붙일 수 있고 여러 행에 걸친 트랜잭션과 제약 조건으로 정합성을 지킵니다. 그래도 접근 패턴은 인덱스와 파티셔닝 설계에 영향을 주고, 단일 노드 관계형 DB 를 애플리케이션에서 여러 대로 나누려면 샤딩을 직접 설계해야 합니다. DynamoDB 나 Cassandra 같은 NoSQL 은 반대로 필요한 질의를 먼저 정하고 그 질의에 맞는 모양으로 데이터를 저장합니다. 파티션 키의 해시로 데이터를 여러 파티션에 나눠 수평 확장이 쉽지만, 서버 측 조인이 없고 키가 아닌 속성으로 찾으려면 보조 인덱스나 전체 스캔 비용이 들며, 트랜잭션도 범위가 제한됩니다. 예를 들어 DynamoDB 의 TransactWriteItems 는 한 번에 100개 동작까지 묶습니다. 이미지나 동영상 같은 큰 파일은 객체 저장소에 두고 DB 에는 경로와 메타데이터만 둡니다. 큰 바이너리를 DB 에 넣으면 항목 크기 제한(DynamoDB 항목 최대 400KB)에 걸리거나 버퍼 캐시·WAL·백업이 커지기 때문입니다. 객체 저장소는 객체 키 단위로 쓰고 읽는 API 라(바이트 범위 읽기는 있지만) 레코드 필드를 갱신하거나 필드 조건으로 질의하는 용도가 아니며, Amazon S3 는 객체 PUT·DELETE 뒤 읽기에 강한 일관성을 제공합니다.
followUps:
- id: io-sd-c07-f1
  order: 1
  promptMd: DynamoDB 에서 '사용자별 주문을 최신순으로 조회' 와 '주문 ID 로 단건 조회' 를 모두 지원하려면 키를 어떻게 설계하나요?
  hintKo: 파티션 키와 정렬 키, 그리고 보조 인덱스를 떠올려 보세요.
  rubricKeywords:
  - 파티션 키 = 사용자 ID, 정렬 키 = 고정 자릿수 UTC 시각#주문 ID(문자열은 바이트 순 정렬)
  - 최신순은 역순 조회(ScanIndexForward=false)
  - 주문 ID 는 별도로 유일하게 생성, 주문 ID 를 키로 하는 GSI 를 Query
  - GSI 읽기는 최종 일관·강한 일관 읽기 불가 → 바로 읽을 땐 기본 테이블 강한 일관 GetItem
  - 핫 파티션 주의
  modelAnswerKo: 기본 테이블의 파티션 키를 사용자 ID, 정렬 키를 주문 시각과 주문 ID 를 이은 문자열로 두면, 한 사용자의 주문이 같은 파티션에 정렬 키 순으로 모여 최신순 범위 조회를 할 수 있고, 같은 시각의 주문 두 건도 기본 키가 겹치지 않습니다. 문자열 정렬 키는 UTF-8 바이트 순으로 정렬되므로 시각은 2026-12-31T08:00:00.000Z 처럼 고정 자릿수 UTC 형식으로 맞추고, 최신순은 ScanIndexForward=false 로 역순 조회합니다. 주문 ID 는 UUID 처럼 따로 유일하게 만들고, 주문 ID 를 파티션 키로 하는 글로벌 보조 인덱스를 만들어 Query 로 단건 조회합니다. 글로벌 보조 인덱스는 테이블과 다른 파티션 키와 정렬 키를 가질 수 있지만, 읽기는 최종 일관이고 강한 일관 읽기를 지원하지 않아 방금 쓴 주문이 잠깐 안 보일 수 있으므로, 결제 직후처럼 바로 읽어야 하면 기본 키를 아는 기본 테이블에서 강한 일관 GetItem 을 씁니다. 주문이 매우 많은 특정 사용자가 한 파티션에 몰리는지, 즉 핫 파티션이 생기는지도 확인합니다.
  maxScore: 10
- id: io-sd-c07-f2
  order: 2
  promptMd: 재고 차감처럼 동시에 같은 행을 갱신하는 작업을 관계형 DB 에서 어떻게 안전하게 하나요?
  hintKo: 읽고 나서 쓰는 사이에 다른 트랜잭션이 끼어드는 경우를 막아야 합니다.
  rubricKeywords:
  - 조건부 갱신 UPDATE ... SET stock = stock - n WHERE id = ? AND stock >= n (n > 0)
  - 갱신된 행이 0개면 조건 불충족(상품 ID 가 유효하면 재고 부족)
  - SELECT ... FOR UPDATE 로 행 잠금
  - 격리 수준과 직렬화 실패 재시도
  - 낙관적 잠금(버전 일치 조건 + 버전 증가, 0행이면 재조회·재시도)
  modelAnswerKo: 가장 간단한 방법은 읽지 않고 조건부 갱신 한 문장으로 처리하는 것입니다. n 이 0 보다 큰 값인지 먼저 검증하고, 'stock 이 n 이상일 때만 n 만큼 빼라' 는 UPDATE 를 실행합니다. 갱신된 행이 0개면 조건이 맞지 않은 것이고, 상품 ID 가 유효하다면 재고 부족입니다. 읽은 값으로 복잡한 계산을 해야 하면 같은 트랜잭션 안에서 SELECT ... FOR UPDATE 로 그 행을 잠그고 갱신하거나, 버전이 읽은 값과 같을 때만 갱신하면서 버전을 함께 올리는(version = version + 1) 낙관적 잠금을 쓰고, 갱신된 행이 0개면 다시 읽어 재시도합니다. 경합이 심한 인기 상품 재고라면 재시도가 몰리므로 조건부 UPDATE 나 행 잠금이 낫습니다. PostgreSQL 기본 격리 수준(Read Committed)에서는 동시 UPDATE 가 앞선 커밋을 기다린 뒤 새 행으로 WHERE 조건을 다시 평가하지만, Repeatable Read 나 Serializable 에서는 동시 갱신이 직렬화 실패로 끝나므로 트랜잭션 재시도를 준비해야 합니다.
  maxScore: 10
- id: io-sd-c07-f3
  order: 3
  promptMd: S3 같은 객체 저장소를 DB 대신 쓰면 안 되는 경우는 언제인가요?
  hintKo: 객체 저장소 API 가 무엇을 단위로 읽고 쓰는지 보세요.
  rubricKeywords:
  - 객체 키 단위 쓰기·읽기(바이트 범위 읽기는 있으나 필드 갱신 API 아님)
  - 필드 조건 질의·인덱스 없음(목록은 키 접두사 기준)
  - 여러 객체 트랜잭션 없음
  - 작은 레코드의 반복 조회·갱신에 필요한 지연·요청 비용을 DB 와 비교
  - 메타데이터는 DB, 본문은 객체 저장소
  modelAnswerKo: 일반 객체 저장소 API 는 객체 키 단위로 쓰고 읽습니다. S3 처럼 바이트 범위 읽기는 지원해도 레코드 필드 단위 갱신이나 질의는 없습니다. 그래서 주문 한 건의 상태 필드만 바꾸거나, 여러 객체를 한 트랜잭션으로 묶거나, 필드 값 조건으로 검색하는 OLTP 작업에는 맞지 않습니다. 목록 조회도 키 접두사 기준이라 '금액이 얼마 이상인 주문' 같은 질의에는 쓸 수 없습니다. 작은 레코드를 자주 조회하고 갱신하는 용도라면 요청마다 드는 비용과 지연이 요구에 맞는지 DB 와 비교해야 합니다. 그래서 검색과 갱신이 필요한 메타데이터는 DB 에 두고, 크고 잘 바뀌지 않는 본문만 객체 저장소에 두는 조합을 씁니다.
  maxScore: 10
---

## 문제

새 서비스의 저장소를 고를 때 관계형 DB, NoSQL(키-값·와이드 컬럼), 객체 저장소 중 무엇을 쓸지 어떤 기준으로 정하나요? 각각의 강점과 한계를 설명하세요.

## 해설

**선택 기준**: 접근 패턴(어떤 키로 무엇을 얼마나 자주 읽고 쓰는가), 트랜잭션·일관성 요구, 규모(데이터 양, 읽기·쓰기 처리량), 데이터 크기와 형태. DynamoDB 설계 문서도 데이터 크기, 데이터 형태, 데이터 속도(피크 질의 부하)를 먼저 파악하라고 한다.

| | 관계형 DB | NoSQL (DynamoDB, Cassandra) | 객체 저장소 (S3) |
|---|---|---|---|
| 설계 방식 | 정규화 후 질의는 조인으로 | 질의를 먼저 정하고 그 모양대로 저장 | 키로 큰 객체를 통째로 저장 |
| 강점 | 다양한 질의, 트랜잭션, 제약 조건 | 파티션 키 해시로 수평 확장, 예측 가능한 키 조회 | 큰 용량, 낮은 저장 비용 |
| 한계 | 단일 노드 DB 를 애플리케이션에서 샤딩하면 설계 부담이 큼 | 서버 측 조인 없음, 키가 아닌 질의는 보조 인덱스·스캔 비용, 트랜잭션 범위 제한 | 객체 키 단위 API: 필드 갱신·필드 질의·여러 객체 트랜잭션 없음 |
| 예 | 주문, 결제, 계정 | 사용자별 타임라인, 세션, 대량 이벤트 | 이미지, 동영상, 백업, 로그 파일 |

**관계형**: 관계형에서도 접근 패턴은 인덱스와 파티셔닝 설계에 영향을 준다. PostgreSQL 의 기본 격리 수준은 Read Committed 다. 더 높은 격리 수준(Repeatable Read, Serializable)을 쓰면 직렬화 실패로 트랜잭션이 중단될 수 있어 애플리케이션이 재시도를 준비해야 한다.

**NoSQL**: DynamoDB 는 파티션 키 값의 해시로 저장될 파티션을 정하고, 같은 파티션 키의 항목은 정렬 키 순으로 모여 범위 조회가 된다. 글로벌 보조 인덱스로 다른 키 조회를 더할 수 있지만 GSI 읽기는 최종 일관이다. Cassandra 문서도 데이터 모델링이 질의 주도(query-driven)라고 설명한다. 트랜잭션은 범위가 제한된다(DynamoDB TransactWriteItems 는 최대 100개 동작).

**객체 저장소**: 큰 파일은 객체 저장소에, 경로와 메타데이터는 DB 에 둔다. 큰 바이너리를 DB 에 직접 넣으면 항목 크기 제한(예: DynamoDB 항목 최대 400KB)에 걸리거나 버퍼 캐시·WAL·백업이 커지고 저장·I/O 비용이 늘기 때문이다. DynamoDB 문서도 큰 속성은 S3 에 두고 객체 키만 항목에 저장하라고 권한다. Amazon S3 는 모든 리전에서 객체 PUT·DELETE 뒤 읽기에 강한 일관성(strong read-after-write)을 제공한다.

한 서비스 안에서도 데이터마다 다른 저장소를 쓰는 경우가 흔하다.
