---
id: io-sd-c03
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
- sd-cache
coreAnswerKo: 가장 흔한 cache-aside는 읽을 때 미스면 DB에서 읽어 캐시를 채우고, 쓸 때는 DB를 갱신한 뒤 캐시 키를 지운다. write-through는 쓸 때 캐시도 함께 갱신해 정상 경로에서는 읽기가 최신이지만 쓰기가 느려지고, write-behind는 캐시에 먼저 쓰고 DB 반영을 늦춰 빠르지만 반영 전 유실 위험이 있다. TTL로 오래된 값의 수명을 제한한다.
pitfalls:
- 쓰기 때 캐시 값을 '갱신'해 동시 쓰기의 반영 순서가 뒤바뀌면 오래된 값이 남는다 (삭제가 더 안전)
- DB 갱신 전에 캐시를 지워 그 사이 읽기가 옛 값을 다시 채운다
- TTL 을 두지 않아 무효화를 놓친 값이 영원히 남는다
- cache-aside 에서 캐시가 비면 모든 미스가 DB 로 간다는 점(DB 가 버틸 수 있는지)을 확인하지 않는다
references:
- title: 'Amazon ElastiCache User Guide: Caching strategies for Memcached (lazy loading, write-through, TTL)'
  url: https://docs.aws.amazon.com/AmazonElastiCache/latest/dg/Strategies.html
- title: Nishtala et al., Scaling Memcache at Facebook (NSDI 2013)
  url: https://www.usenix.org/system/files/conference/nsdi13/nsdi13-final170_update.pdf
rubric:
  mustHave:
  - cache-aside 의 읽기·쓰기 흐름
  - 무효화와 TTL
  criteria:
  - id: c1
    desc: cache-aside 의 읽기 미스 처리와 쓰기 시 무효화를 정확히 설명한다
    points: 4
    probeKo: "cache-aside에서 읽을 때 캐시에 값이 없으면 어떤 순서로 처리하고, 데이터를 수정할 때 캐시는 어떻게 하나요?"
  - id: c2
    desc: write-through·write-behind 의 장단점과 실패 시 동작을 비교한다
    points: 3
    probeKo: "write-through와 write-behind는 각각 무엇을 얻고 무엇을 잃나요? 캐시나 저장소가 실패하면 어떻게 되나요?"
  - id: c3
    desc: TTL 과 무효화의 역할, 일관성 위험을 설명한다
    points: 3
    probeKo: "TTL이 없으면 어떤 문제가 생기고, 무효화와는 역할이 어떻게 다른가요?"
  modelAnswerKo: cache-aside, 다른 이름으로 lazy loading 은 애플리케이션이 먼저 캐시를 보고 없으면 DB 에서 읽어 캐시에 넣는 방식입니다. 실제로 읽히는 데이터만 캐시에 들어가고, 캐시 노드가 죽어도 DB 가 미스 부하를 견디는 한 동작합니다. 쓸 때는 캐시를 먼저 지우면 그 사이 읽기가 옛 값을 다시 채우므로, DB 를 먼저 갱신한 뒤 캐시 키를 지웁니다. 값을 덮어쓰기보다 지우는 이유는 서로 다른 값을 쓰는 동시 쓰기가 역순으로 도착해도 모두 같은 멱등 삭제라 옛 값이 남지 않고, 다음 읽기가 DB 에서 최신 값을 채우기 때문입니다. 그래도 남는 읽기 미스와 쓰기의 경쟁은 TTL 로 수명 상한을 둡니다. write-through 는 쓸 때 캐시도 함께 갱신해 정상 경로에서는 읽기가 새 값을 바로 보지만(동시 쓰기가 캐시에 역순으로 반영되면 예외라 버전 검사가 필요합니다), 쓰기마다 두 곳을 거쳐 느려지고 안 읽힐 데이터도 캐시를 차지합니다. 캐시 갱신이 실패하면 키를 지우거나 재시도해야 합니다. write-behind 는 캐시에 먼저 쓰고 DB 반영을 모아서 늦게 해 쓰기가 빠르지만, DB 에 반영되기 전에 캐시가 죽으면 그 데이터를 잃으므로 영속 로그나 큐가 필요합니다. cache-aside 와 write-through 에서는 TTL 을 둬서 무효화나 갱신이 누락된 값의 수명을 제한하고, write-through 로 쌓인 안 읽히는 데이터도 정리되게 합니다. 만료되거나 처음 읽는 키는 DB 에서 읽어 채웁니다.
followUps:
- id: io-sd-c03-f1
  order: 1
  promptMd: cache-aside 에서 DB 갱신 뒤 키를 지웠는데도 오래된 값이 캐시에 남는 경우를 설명하고, 완화책을 말하세요.
  hintKo: 읽기 미스와 쓰기가 동시에 일어나는 순서를 그려 보세요.
  rubricKeywords:
  - 읽기가 미스로 옛 값을 읽고, 쓰기 후 삭제가 먼저 끝난 뒤 옛 값을 set
  - 짧은 TTL 로 피해 상한
  - lease 로 늦은 set 거부
  - 버전 비교는 삭제 후에도 버전 표식이 남아야 효과
  - 지연 재삭제는 완화책
  modelAnswerKo: 읽기 요청 A 가 캐시 미스로 DB 에서 옛 값을 읽었는데 아직 캐시에 넣기 전입니다. 그 사이 쓰기 B 가 DB 를 갱신하고 캐시 키를 지웁니다. 그다음 A 가 들고 있던 옛 값을 캐시에 넣으면 오래된 값이 TTL 이 끝날 때까지 남습니다. 완화책으로는 먼저 TTL 을 짧게 둬서 피해 시간을 제한합니다. Facebook memcache 의 lease 는 미스 때 토큰을 주고 그 사이 삭제가 일어나면 토큰을 무효로 해서 늦은 set 을 거부합니다. 값에 버전을 붙여 더 새 버전만 받게 하려면 키를 지운 뒤에도 비교할 버전 표식을 남기고 원자적으로 비교해야 합니다. 쓰기 후 잠시 뒤 한 번 더 지우는 지연 재삭제는 확률을 낮추는 완화책입니다.
  maxScore: 10
- id: io-sd-c03-f2
  order: 2
  promptMd: TTL 을 얼마로 둘지 어떻게 정하나요?
  hintKo: 오래된 값을 보여 줘도 되는 시간과 DB 부하를 함께 보세요.
  rubricKeywords:
  - 허용 가능한 최대 오래됨
  - TTL 은 캐시에 들어간 시점부터의 수명
  - TTL 이 짧을수록 미스·DB 부하 증가
  - 데이터 변경 빈도
  - 만료 시각이 몰리지 않게 지터(상한 안에서)
  modelAnswerKo: 먼저 이 데이터가 얼마나 오래된 값을 보여 줘도 괜찮은지가 상한입니다. TTL 은 값이 캐시에 들어간 시점부터의 수명이므로, 이미 오래된 값을 늦게 채웠다면 실제 오래됨은 그보다 길 수 있다는 점도 감안합니다. 가격이나 재고처럼 민감한 값은 짧게, 프로필 이름처럼 잘 안 바뀌고 틀려도 피해가 작은 값은 길게 둡니다. TTL 이 짧을수록 미스가 늘어 DB 부하가 커지므로 적중률과 DB 용량을 보고 조정합니다. 많은 키가 같은 시각에 만료되어 DB 에 한꺼번에 몰리지 않도록 TTL 에 무작위 지터를 섞되, 지터를 더한 값도 허용 상한을 넘지 않게 합니다.
  maxScore: 10
- id: io-sd-c03-f3
  order: 3
  promptMd: CDN 에 올린 정적 파일이나 이미지를 바꿨는데 사용자가 계속 옛 파일을 봅니다. 어떻게 설계해야 했나요?
  hintKo: 캐시를 지우는 것과 이름을 바꾸는 것 중 무엇이 확실한지 생각해 보세요.
  rubricKeywords:
  - CDN 엣지·브라우저 캐시에 남음
  - 무효화는 전파 시간이 있고 브라우저 캐시는 지울 수 없음
  - 내용 해시를 넣은 버전 URL
  - 버전 URL 은 긴 TTL
  - 버전 없는 변경 가능한 응답은 짧은 TTL·재검증
  modelAnswerKo: CDN 엣지와 브라우저가 각각 캐시하고 있어서 원본을 바꿔도 TTL 이 끝날 때까지 옛 파일이 나갑니다. CDN 에 무효화 요청을 보낼 수는 있지만 전파에 시간이 걸리고, 사용자 브라우저에 이미 저장된 사본은 지울 수 없습니다. 그래서 파일 이름이나 URL 에 내용 해시나 버전을 넣어 내용이 바뀌면 다른 URL 이 되게 합니다. 버전 URL 은 아주 긴 TTL 로 캐시해도 되고, 그 URL 을 가리키는 HTML 처럼 버전이 없고 바뀔 수 있는 응답에는 짧은 TTL 이나 재검증을 적용합니다.
  maxScore: 10
---

## 문제

캐시 전략 cache-aside(lazy loading), write-through, write-behind(write-back)를 비교하세요. 쓰기 때 캐시를 어떻게 다뤄야 하는지, TTL 은 왜 필요한지도 설명하세요.

## 해설

| 전략 | 읽기 | 쓰기 | 장점 | 단점 |
|---|---|---|---|---|
| cache-aside | 미스면 DB 에서 읽어 캐시에 넣음 | DB 갱신 후 캐시 키 삭제 | 읽히는 데이터만 캐시, 캐시 노드 장애에도 DB 로 동작 | 첫 읽기는 느림(미스), 동시성 때문에 잠깐 오래된 값 가능, 캐시가 비면 DB 에 미스가 몰림 |
| write-through | 캐시에서(미스면 DB 에서 읽어 채움) | DB 와 캐시를 함께 갱신 | 갱신이 성공하면 읽기가 바로 최신 | 쓰기 지연 증가, 안 읽힐 데이터도 캐시 차지, 캐시 갱신 실패·동시 쓰기 시 무효화나 버전 검사 필요 |
| write-behind | 캐시에서(미스면 DB 에서 읽어 채움) | 캐시에 먼저 쓰고 DB 는 나중에 묶어서 | 쓰기 빠름, 같은 키의 쓰기를 병합하면 DB 쓰기 감소 | DB 반영 전 캐시 장애 시 유실(영속 로그·큐 필요), 반영 전 값이 만료·축출되면 안 됨 |
| refresh-ahead | 캐시에서 | — | 만료 전에 미리 갱신해 미스 지연 감소 | 예측이 틀리면 불필요한 갱신 |

ElastiCache 사용자 가이드는 lazy loading 과 write-through 의 장단점을 비교하고 둘 다 TTL 을 더해 쓰라고 권한다.

**쓰기 때 갱신보다 삭제**: 두 쓰기가 동시에 캐시를 갱신하면 DB 와 캐시에 반영되는 순서가 달라져 캐시에 오래된 값이 남을 수 있다. 삭제하면 다음 읽기가 DB 에서 다시 채우므로 이 역전이 남지 않는다. Facebook 의 memcache 논문은 갱신 대신 삭제를 택한 이유로 삭제가 멱등이라는 점을 든다.

**순서**: DB 를 먼저 갱신하고 캐시를 지운다. 캐시를 먼저 지우면 DB 갱신 전에 들어온 읽기가 옛 값을 다시 채운다. DB 를 먼저 갱신해도 미스 중이던 읽기가 늦게 옛 값을 넣는 경쟁은 남는다. Facebook 은 이를 lease(미스 때 받은 토큰이 삭제로 무효화되면 늦은 set 을 거부)로 막았다.

**TTL**: 무효화를 놓치거나 위 경쟁이 일어나도 캐시에 남는 시간에 상한을 둔다. cache-aside 에서 캐시는 진실의 원천이 아니라 DB 의 사본이다. write-behind 는 반대로 DB 가 캐시보다 뒤처져 있으므로, DB 에 반영되기 전의 값(dirty)이 TTL 이나 축출로 지워지면 안 되고(축출하려면 먼저 DB 에 반영), 내구성을 약속한다면 영속 로그나 큐에 기록한 뒤에 쓰기 성공을 응답한다.
