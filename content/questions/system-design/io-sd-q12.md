---
id: io-sd-q12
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
  - 'Gemini(gemini-4-carbon high) 2회: 1차에서 c10·c12 correct, 나머지 6장 needs-fix. 반영 내용은 서로 다른 RPC 의 데드라인 전파, DNS 남은 TTL·serve-stale, 가중치 라우팅 단서, 큐 적체 해소 시간과 FIFO 대기 구분 등. 2차는 8장 모두 VERDICT correct'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 7건(TTL 하한 표현, CloudFront 최소 TTL 이 개인화 응답을 캐시하는 문제, 적체 10시간과 새 메시지 대기 구분, 적응형 스로틀링의 requests 계수, DETACH 는 데이터를 남김, S3 만료는 비동기, DynamoDB TTL 은 보통 며칠 안)과 P1 반영. 2차 FIXED·PARTIAL 세부 보강'
  - 출처는 공식 문서(RFC 1035·6891·9110·9111·9745, Route 53·CloudFront·S3·SQS·DynamoDB·PostgreSQL·gRPC 문서, Google SRE 책, Mitzenmacher 2001 논문) 기준. 확인되지 않은 벤더 동작 주장은 넣지 않음
  at: '2027-01-01'
scopeRefs:
- sd-storage
coreAnswerKo: 하루 2TB 로그를 1년 보관하면 약 730TB다. 최근 데이터는 시간 범위로 파티셔닝한 빠른 저장소에 두고, 오래된 데이터는 객체 저장소로 옮겨 수명 주기 규칙으로 저장 등급을 낮추고 만료시킨다. 오래된 파티션은 DELETE 대신 통째로 떼거나 지운다. 해시 분산 저장소에서 키에 날짜만 넣으면 오늘 쓰기가 한 키에 몰리므로 출처나 버킷 번호를 함께 넣는다.
pitfalls:
- 오래된 데이터를 큰 DELETE 로 지워 부하와 VACUUM 비용을 만든다
- 모든 기간의 데이터를 같은 비싼 저장소에 둔다
- 해시 분산 저장소에서 파티션 키를 날짜 하나로 둬 오늘 쓰기가 한 키에 몰린다
- DynamoDB TTL 이 만료 시각에 정확히 지운다고 가정한다 (보통 며칠 안에 지우고, 그전엔 읽기에 나타날 수 있음)
- 보관 기간 규정과 삭제 요구(만료)를 저장소 설계에 넣지 않는다
references:
- title: 'PostgreSQL docs: Table partitioning (range partitions, pruning, DROP/DETACH)'
  url: https://www.postgresql.org/docs/current/ddl-partitioning.html
- title: 'PostgreSQL docs: ALTER TABLE (DETACH PARTITION CONCURRENTLY restrictions)'
  url: https://www.postgresql.org/docs/current/sql-altertable.html
- title: 'Amazon S3 User Guide: Managing the lifecycle of objects (transition, expiration)'
  url: https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lifecycle-mgmt.html
- title: 'Amazon S3 User Guide: Transitioning objects (128 KB default minimum, transition request cost)'
  url: https://docs.aws.amazon.com/AmazonS3/latest/userguide/lifecycle-transition-general-considerations.html
- title: 'Amazon S3 User Guide: Expiring objects (asynchronous removal, delete markers)'
  url: https://docs.aws.amazon.com/AmazonS3/latest/userguide/lifecycle-expire-general-considerations.html
- title: 'Amazon DynamoDB Developer Guide: Time to Live (TTL)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/TTL.html
- title: 'Amazon DynamoDB Developer Guide: Write sharding (partition key suffixes)'
  url: https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-partition-key-sharding.html
rubric:
  mustHave:
  - 규모 계산과 데이터 계층(핫·콜드) 분리
  - 시간 기반 파티셔닝과 만료
  criteria:
  - id: c1
    desc: 구간별 원시 데이터 양을 계산한다(최근 7일 14TB, 8~90일 166TB, 91~365일 550TB, 1년 누적 약 730TB)
    points: 2
    probeKo: "구간별로 쌓이는 로그는 각각 몇 TB인가요? 최근 7일, 90일까지, 1년까지로 나눠 주세요."
  - id: c2
    desc: 최근·90일·1년 데이터의 저장소를 양과 접근 패턴으로 나누고, 90일까지의 가끔 조회를 어떻게 처리할지 말한다
    points: 2
    probeKo: "구간마다 어디에 두겠습니까? 90일 안쪽 데이터를 가끔 조회할 때는 어떻게 하겠습니까?"
  - id: c3
    desc: 시간 범위 파티셔닝, 파티션 제외(pruning), 파티션 단위 삭제의 이점을 설명한다
    points: 2
    probeKo: "이 로그 데이터를 저장소 안에서 어떻게 배치하겠습니까? 그 배치를 고른 이유도 말씀해 주세요."
  - id: c4
    desc: 객체 저장소 수명 주기 규칙(등급 전환, 비동기 만료와 삭제 확인)을 설명한다
    points: 2
    probeKo: "오래된 로그 파일은 어떤 방식으로 옮기고 지우겠습니까? 그 방식의 주의점은요?"
  - id: c5
    desc: 키-값 저장소에서 날짜 키의 쓰기 쏠림과 해결(출처·버킷 번호 접미사), TTL 의 지연 삭제를 설명한다
    points: 2
    probeKo: "키-값 저장소의 파티션 키는 어떻게 설계하겠습니까? 그 설계의 위험과 TTL 만료의 동작도 말씀해 주세요."
  modelAnswerKo: 하루 2TB 라면 압축·복제 전 원시량으로 최근 7일이 14TB, 8~90일이 166TB, 91~365일이 550TB 로 1년 누적 약 730TB 입니다. 모두 같은 저장소에 두면 비용이 크고, 대부분의 조회는 최근 데이터에 몰리므로 계층을 나눕니다. 최근 7일은 장애 조사처럼 빠른 필터 질의가 몰리므로 그런 질의가 되는 저장소에 두고 시간 범위로 파티셔닝합니다. PostgreSQL 이라면 날짜별 범위 파티션을 만들어, 기간 조건이 있는 질의는 플래너가 해당하지 않는 파티션을 건너뛰는 파티션 제외로 빨라집니다. 기간이 지난 파티션은 큰 DELETE 대신 DETACH 해서 부모에서 떼어 내고(데이터는 남음), 열 지향 파일로 객체 저장소에 내보내 건수와 조회 가능 여부를 확인한 뒤 DROP 합니다. 대량 DELETE 보다 훨씬 빠르고 VACUUM 부담도 없습니다. 90일까지는 바로 읽을 수 있는 등급에 둬 가끔 조회를 분석 엔진으로 바로 처리하고, 그 뒤 보관 등급은 읽기 전에 복원이 필요할 수 있습니다. Amazon S3 같은 객체 저장소에는 수명 주기 규칙으로 접근이 줄면 낮은 저장 등급, 더 지나면 보관 등급으로 전환하고 기간이 지나면 만료시킵니다. S3 에서는 전환에 요청 비용과 최소 보관 기간 요금이 있을 수 있고, 만료는 비동기이며 버전 관리 버킷에서는 현재 버전 만료가 삭제 마커만 만들므로, 규정 기한은 이벤트 시각 기준으로 따로 추적하고, 기한에 남은 버전을 찾아 직접 지우고 확인합니다. DynamoDB 의 TTL 은 보통 만료 뒤 며칠 안에 지우므로 읽을 때 만료를 직접 거르고 규정 삭제를 TTL 에만 맡기지 않습니다. 또 해시로 분산하는 저장소에서 파티션 키를 날짜 하나로 두면 오늘 쓰기가 한 키에 몰리므로, 날짜에 출처나 0~N−1 버킷 번호를 붙여 쓰기를 나누고 읽을 때 N 개 키를 합칩니다.
followUps:
- id: io-sd-q12-f1
  order: 1
  promptMd: PostgreSQL 테이블의 오래된 로그를 매일 밤 DELETE ... WHERE created_at < now() - interval '7 days' 로 지우고 있습니다. 무엇이 문제이고 어떻게 바꾸나요?
  hintKo: 지운 행이 실제로 어떻게 정리되는지 생각해 보세요.
  rubricKeywords:
  - 대량 DELETE 는 느리고 WAL·I/O 부하 발생
  - 죽은 행 정리를 위한 VACUUM 부담
  - 날짜별 범위 파티션으로 전환
  - DETACH(데이터 남음) → 내보내기·건수·조회 확인 → DROP
  - DETACH 의 부모 잠금 고려, 새 파티션 미리 생성
  modelAnswerKo: 하루치 대량의 행을 DELETE 로 지우면 행마다 삭제를 기록하므로 오래 걸리고 많은 로그와 I/O 를 만들며, PostgreSQL 에서는 지운 행이 공간을 차지한 채 남아 VACUUM 이 정리해야 합니다. 테이블을 날짜별 범위 파티션으로 바꾸면 기간이 지난 파티션을 통째로 처리할 수 있습니다. DETACH PARTITION 은 파티션을 부모에서 떼어 내되 테이블과 데이터는 남기고, DROP TABLE 은 지웁니다. 보관이 필요하면 떼어 내고 내보낸 뒤 확인하고 지웁니다. PostgreSQL 문서는 이것이 대량 DELETE 보다 훨씬 빠르고 VACUUM 부담도 없다고 설명합니다. DETACH 는 부모 테이블에 강한 잠금을 잡으므로, 부모에 더 약한 잠금만 잡는 CONCURRENTLY 옵션(PostgreSQL 14 부터, 트랜잭션 블록 안이나 기본 파티션이 있는 테이블에서는 못 씀)이나 한가한 시간을 고려합니다. 다음 날의 파티션은 미리 만들어 두어 쓰기가 실패하지 않게 합니다.
  maxScore: 10
- id: io-sd-q12-f2
  order: 2
  promptMd: Amazon S3 수명 주기 규칙으로 저장 등급을 낮출 때 고려할 점은 무엇인가요?
  hintKo: 싼 저장 등급이 무엇을 대가로 싼지 보세요.
  rubricKeywords:
  - 접근 빈도가 낮은 등급은 저장 비용이 싸고 조회 비용·지연이 큼
  - 전환 요청 비용·최소 보관 기간 요금(만료 자체는 무료)
  - 작은 객체가 많으면 전환 비용이 절감보다 클 수 있음 → 묶어서 큰 파일로
  - 만료는 비동기, 버전 관리 버킷은 삭제 마커 → 이전 버전 규칙과 삭제 확인
  - 보관 기간은 이벤트 시각 기준
  modelAnswerKo: 접근 빈도가 낮은 등급과 보관용 등급은 저장 비용이 싼 대신 조회 비용이 비싸거나 데이터를 꺼내는 데 시간이 걸립니다. 그래서 실제 조회 패턴을 보고 전환 시점을 정합니다. 수명 주기 전환 요청에는 비용이 들고 등급에 따라 최소 보관 기간 요금도 있어, 작은 객체가 아주 많으면 전환 비용이 저장 절감보다 클 수 있으므로(S3 는 기본적으로 128KB 보다 작은 객체를 전환하지 않음) 로그를 시간 단위의 큰 파일로 묶습니다. 만료 자체에는 요금이 없지만(최소 보관 기간 전에 만료하면 그 기간만큼은 청구됨) 비동기로 처리되고, 버전 관리 버킷에서는 현재 버전 만료가 삭제 마커만 추가하므로 이전 버전 만료 규칙도 둬야 합니다. S3 의 일수 기준 규칙은 객체 생성 시각에 일수를 더해 다음 자정(UTC)으로 올림한 때에 동작하므로, 7일 뒤 옮긴 파일의 규칙 일수는 그만큼 줄인 추정치일 뿐입니다. 규정 기한은 이벤트 시각 기준으로 따로 추적하고, 기한에 인벤토리 등으로 남은 버전을 찾아 직접 지우고 확인합니다.
  maxScore: 10
- id: io-sd-q12-f3
  order: 3
  promptMd: DynamoDB 에 서비스별 최근 이벤트를 저장하면서 파티션 키를 '날짜' 로 했더니 쓰기가 제한됩니다. 왜 그렇고 어떻게 고치나요?
  hintKo: 같은 순간에 쓰는 항목들이 어떤 파티션 키 값을 갖는지 보세요.
  rubricKeywords:
  - 오늘 쓰는 모든 항목이 같은 파티션 키 값 → 핫 키
  - 서비스 이름 등 출처를 키에 포함
  - 날짜 + 버킷 번호(0~N−1) 접미사로 쓰기 분산
  - 읽을 때 N 개 키를 조회해 합침
  - N 은 쓰기량과 읽기 비용 사이 절충
  modelAnswerKo: 파티션 키가 날짜면 오늘 쓰는 모든 항목이 같은 키 값을 가져 핫 키가 되고, 그 키가 감당하는 처리량을 넘으면 쓰기가 제한됩니다. 서비스 이름처럼 쓰기를 나누는 출처를 키에 넣을 수 있지만 한 서비스가 쓰기 대부분을 차지하면 부족하므로, 날짜 뒤에 0부터 N−1 까지의 버킷 번호를 무작위나 해시로 붙여 쓰기를 N 개 키로 나눕니다. 대신 하루치를 읽을 때는 N 개 키를 모두 조회해 합쳐야 하므로, N 은 쓰기량과 읽기 비용 사이에서 정합니다. DynamoDB 문서는 이를 쓰기 샤딩이라고 부릅니다.
  maxScore: 10
---

## 문제

여러 서비스가 내보내는 애플리케이션 이벤트 로그가 하루 2TB 씩 쌓입니다. 엔지니어는 최근 7일 로그를 장애 분석에 자주 조회하고, 90일까지는 가끔 조회하며, 규정상 1년 동안 보관한 뒤 지워야 합니다. 저장소와 데이터 배치, 오래된 데이터 처리 방법을 설계하세요. 서비스별 최근 이벤트를 DynamoDB 같은 해시 분산 키-값 저장소에도 둔다면 파티션 키 설계와 TTL 만료를 어떻게 다룰지도 말하세요.

## 해설

**규모**
| 구간 | 양 | 접근 |
|---|---|---|
| 1~7일(최근 7일) | 14TB | 자주, 빠른 질의 |
| 8~90일 | 166TB | 가끔 |
| 91~365일 | 550TB | 드묾, 보관 규정 |
| 1년 누적 | 약 730TB | 압축·복제·인덱스 전 원시량 |

**최근 데이터(핫)**: 시간 범위로 파티셔닝한다. PostgreSQL 이라면 날짜별 범위 파티션을 두면 기간 조건 질의가 해당 없는 파티션을 건너뛴다(파티션 제외). 기간이 지난 파티션은 `DETACH PARTITION` 으로 부모에서 떼어 내고(테이블과 데이터는 남음), 내보내 건수와 조회 가능 여부를 확인한 뒤 `DROP TABLE` 로 지운다. 대량 DELETE 보다 훨씬 빠르고 VACUUM 부담이 없다(PostgreSQL 문서). DETACH 는 부모 테이블에 강한 잠금을 잡는다. `DETACH ... CONCURRENTLY`(PostgreSQL 14 부터)는 부모에 더 약한 잠금만 잡지만 트랜잭션 블록 안에서는 쓸 수 없고, 기본(DEFAULT) 파티션이 있는 테이블에서도 쓸 수 없다(ALTER TABLE 문서). 아니면 한가한 시간에 한다. 다음 파티션은 미리 만든다.

**오래된 데이터(콜드)**: 열 지향 파일로 묶어 객체 저장소에 옮긴다. 90일까지는 바로 읽을 수 있는 등급에 둬 가끔 조회를 분석 엔진으로 바로 처리하고, 그 뒤의 보관 등급 중 복원이 필요한 등급은 읽기 전에 복원 단계를 거친다. 작은 객체가 많으면 요청·전환 비용이 커지므로 시간 단위의 큰 파일로 묶는다.

**수명 주기** (Amazon S3)
- 전환: 접근이 줄면 낮은 저장 등급, 더 지나면 보관 등급으로. 전환 요청 비용과 등급별 최소 보관 기간 요금이 있을 수 있고, 128KB 보다 작은 객체는 기본적으로 전환하지 않는다.
- 만료: 만료 자체는 무료지만(최소 보관 기간 전에 만료하면 그 기간만큼 청구) 비동기로 처리된다. 버전 관리 버킷에서는 현재 버전 만료가 삭제 마커만 추가하므로 이전 버전 만료 규칙도 둔다.
- 규정 기한: S3 의 일수 기준 규칙은 객체 생성 시각에 일수를 더해 다음 자정(UTC)으로 올림한 때 동작하므로, 7일 뒤 옮긴 파일의 규칙 일수는 추정치다. 기한은 이벤트 시각 기준으로 따로 추적하고, 기한에 인벤토리 등으로 남은 버전을 찾아 직접 지우고 확인한다.

**TTL**: DynamoDB TTL 은 보통 만료 뒤 며칠 안에 항목을 지우고, 첫 삭제는 쓰기 용량을 쓰지 않는다(글로벌 테이블 복제본으로 가는 삭제는 용량을 씀). 지워지기 전에는 읽기에 나타날 수 있으므로 만료 시각을 직접 거르고, 규정 준수 삭제를 TTL 에만 맡기지 않는다.

**쓰기 쏠림**: 해시 분산 저장소에서 파티션 키를 날짜 하나로 두면 오늘 쓰기가 한 키에 몰리는 핫 키가 된다. 출처(서비스 이름)를 넣어도 한 서비스가 쓰기 대부분을 차지하면 부족하므로 버킷 번호(0~N−1)를 붙여 쓰기를 나누고, 읽을 때 N 개 키를 모아 합친다(DynamoDB 쓰기 샤딩).
