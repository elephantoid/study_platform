---
id: io-sd-c10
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
  - 'Gemini(gemini-4-carbon high) 2회: 1차에서 c10·c12 correct, 나머지 6장 needs-fix. 반영 내용은 서로 다른 RPC 의 데드라인 전파, DNS 남은 TTL·serve-stale, 가중치 라우팅 단서, 큐 적체 해소 시간과 FIFO 대기 구분 등. 2차는 8장 모두 VERDICT correct'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 7건(TTL 하한 표현, CloudFront 최소 TTL 이 개인화 응답을 캐시하는 문제, 적체 10시간과 새 메시지 대기 구분, 적응형 스로틀링의 requests 계수, DETACH 는 데이터를 남김, S3 만료는 비동기, DynamoDB TTL 은 보통 며칠 안)과 P1 반영. 2차 FIXED·PARTIAL 세부 보강'
  - 출처는 공식 문서(RFC 1035·6891·9110·9111·9745, Route 53·CloudFront·S3·SQS·DynamoDB·PostgreSQL·gRPC 문서, Google SRE 책, Mitzenmacher 2001 논문) 기준. 확인되지 않은 벤더 동작 주장은 넣지 않음
  at: '2027-01-01'
scopeRefs:
- sd-cache
coreAnswerKo: CDN은 사용자 가까운 엣지에 응답을 캐시해 지연, 원본 부하, 전송 비용을 줄인다. 무엇을 얼마나 캐시할지는 Cache-Control(max-age, 공유 캐시용 s-maxage, private, no-store, no-cache)과 ETag 재검증으로 정하고, 캐시 키에 넣는 헤더·쿠키·쿼리가 많을수록 적중률이 떨어진다. 자주 바뀌는 파일은 무효화보다 버전이 붙은 파일 이름으로 바꾼다.
pitfalls:
- no-cache 를 '캐시하지 마라' 로 이해한다 (저장은 되지만 쓰기 전에 재검증해야 함, 저장 금지는 no-store)
- 로그인 사용자별 응답을 공유 캐시에 저장되게 둬 다른 사용자에게 보여 준다
- 추적용 쿼리 파라미터나 불필요한 헤더를 캐시 키에 넣어 적중률을 떨어뜨린다
- 배포 때마다 같은 파일 이름을 덮어쓰고 무효화에 의존해, 브라우저·프록시 캐시에 옛 파일이 남는다
references:
- title: 'RFC 9111: HTTP Caching'
  url: https://www.rfc-editor.org/rfc/rfc9111
- title: 'Amazon CloudFront Developer Guide: Control the cache key with a policy'
  url: https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/controlling-the-cache-key.html
- title: 'Amazon CloudFront Developer Guide: Understand cache policies (minimum TTL vs no-store/private)'
  url: https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/cache-key-understand-cache-policy.html
- title: 'Amazon CloudFront Developer Guide: Invalidating files vs versioned file names'
  url: https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/Invalidation.html
- title: 'Amazon CloudFront Developer Guide: Origin Shield'
  url: https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/origin-shield.html
- title: 'RFC 5861: HTTP Cache-Control Extensions for Stale Content'
  url: https://www.rfc-editor.org/rfc/rfc5861
rubric:
  mustHave:
  - Cache-Control 지시자의 의미
  - 캐시 키와 갱신 방법(버전 파일 이름·무효화)
  criteria:
  - id: c1
    desc: CDN 의 역할(엣지 캐시로 지연·원본 부하·전송 비용 감소)을 설명한다
    points: 2
    probeKo: "CDN이 성능과 비용을 개선하는 원리를 설명해 주시겠어요?"
  - id: c2
    desc: Cache-Control 지시자(max-age, s-maxage, private, no-store, no-cache)와 ETag·304 재검증을 정확히 설명한다
    points: 4
    probeKo: "Cache-Control의 주요 지시자를 하나씩 설명해 주시고, 캐시가 만료된 뒤 재검증은 어떤 요청과 응답으로 이뤄지나요?"
  - id: c3
    desc: 캐시 키 설계가 적중률에 미치는 영향을 설명한다
    points: 2
    probeKo: "캐시 키에 무엇을 넣고 빼느냐가 어떤 결과 차이를 만드나요?"
  - id: c4
    desc: 콘텐츠 갱신 방법으로 무효화와 버전 파일 이름을 비교한다
    points: 2
    probeKo: "콘텐츠를 바꿀 때 두 방법 중 무엇을 기본으로 쓰고, 왜 그런가요?"
  modelAnswerKo: CDN 은 사용자 가까운 엣지 서버에 응답을 캐시해, 같은 콘텐츠를 다시 요청하면 원본까지 가지 않고 엣지에서 돌려줍니다. 지연이 줄고 원본 부하와 전송 비용도 줄어듭니다. 무엇을 얼마나 캐시할지는 원본이 Cache-Control 헤더로 정합니다(RFC 9111). max-age 는 모든 캐시에서 응답이 신선한 시간이고, s-maxage 는 CDN 같은 공유 캐시에만 적용되며 공유 캐시에서는 max-age 보다 우선하고, 만료된 뒤에는 재검증 없이 쓸 수 없습니다. private 은 브라우저 같은 개인 캐시만 저장할 수 있다는 뜻이고, no-store 는 저장 자체를 금지합니다. no-cache 는 저장은 되지만 쓰기 전에 원본에 재검증해야 한다는 뜻입니다. 재검증은 응답의 ETag 를 If-None-Match 로 보내 바뀌지 않았으면 본문 없는 304 를 받는 방식이라 전송량을 줄입니다. CDN 은 캐시 키로 같은 객체인지 판단하는데, CloudFront 는 캐시 정책으로 어떤 헤더, 쿠키, 쿼리 문자열을 키에 넣을지 정합니다. 키에 넣는 값이 많을수록 같은 콘텐츠가 여러 객체로 나뉘어 적중률이 떨어지므로 응답을 실제로 바꾸는 값만 넣습니다. 엣지와 원본 사이에 Origin Shield 같은 캐시 계층을 하나 더 두면 여러 엣지의 미스가 한곳으로 모여 원본 부하가 더 줄어듭니다. 콘텐츠를 바꿀 때는 엣지 캐시를 무효화할 수도 있지만, 자주 바뀌는 파일은 내용이 바뀔 때마다 이름에 버전을 붙이는 쪽을 CloudFront 문서가 권합니다. 무효화는 브라우저나 회사 프록시 캐시에 남은 옛 파일까지 지우지 못하고, 버전 이름은 되돌리기도 쉽고 무효화 비용도 들지 않기 때문입니다.
followUps:
- id: io-sd-c10-f1
  order: 1
  promptMd: 웹 앱 배포에서 HTML 과 JS·CSS 파일의 캐시 정책을 어떻게 다르게 두나요?
  hintKo: 어떤 파일이 다른 파일의 이름을 가리키는지 보세요.
  rubricKeywords:
  - JS·CSS 는 내용 해시를 파일 이름에 넣고 긴 max-age
  - HTML 은 짧은 max-age 나 no-cache(재검증)
  - HTML 이 새 파일 이름을 가리켜 배포 반영
  - 옛 파일은 한동안 남겨 진행 중인 세션 보호
  - 무효화는 HTML 같은 소수 경로에만
  modelAnswerKo: JS 와 CSS 는 빌드할 때 내용 해시를 파일 이름에 넣고 아주 긴 max-age 를 줍니다. 내용이 바뀌면 이름이 바뀌므로 오래 캐시해도 옛 내용을 보여 줄 일이 없습니다. HTML 은 이 파일 이름들을 가리키므로 짧은 max-age 나 no-cache 로 자주 재검증하게 해, 배포하면 새 HTML 이 새 파일 이름을 가리키게 합니다. 옛 파일은 이미 열려 있는 페이지가 계속 불러갈 수 있으므로 한동안 지우지 않습니다. 무효화가 필요하면 HTML 같은 소수의 경로에만 씁니다.
  maxScore: 10
- id: io-sd-c10-f2
  order: 2
  promptMd: 상품 상세 API 의 CDN 적중률이 낮습니다. 캐시 키를 어떻게 점검하나요?
  hintKo: 같은 응답인데 다른 키가 되는 경우를 찾아보세요.
  rubricKeywords:
  - 추적용 쿼리(utm 등)·무관한 쿠키가 키에 들어가 있는지
  - 쿼리 순서·대소문자 차이로 키가 갈리는지
  - 응답이 값이 아주 다양한 헤더(User-Agent 등)에 따라 달라져 키나 Vary 가 그만큼 갈리는지
  - 응답을 실제로 바꾸는 값만 키에 포함
  - TTL 이 너무 짧지 않은지
  modelAnswerKo: 같은 응답인데 다른 캐시 키가 되는 원인을 찾습니다. 마케팅 추적용 쿼리 파라미터나 응답과 무관한 쿠키가 키에 들어가 있으면 사용자마다 다른 키가 됩니다. 응답이 User-Agent 처럼 값이 아주 다양한 헤더에 따라 달라지게 만들어 두면, CloudFront 에서는 그 헤더를 캐시 키에 넣어야 하므로 객체가 그만큼 쪼개지고, 일반 HTTP 캐시에서도 Vary 로 선언된 그 헤더 값이 다른 요청에는 저장된 응답을 재검증 없이 쓸 수 없어 적중률이 떨어집니다. 응답을 실제로 바꾸는 값, 예를 들어 상품 ID 와 언어만 키에 넣고 나머지는 빼거나 원본으로만 전달합니다. TTL 이 지나치게 짧아 금방 만료되는지도 확인합니다.
  maxScore: 10
- id: io-sd-c10-f3
  order: 3
  promptMd: 로그인 사용자마다 다른 내용이 섞인 페이지는 CDN 에서 어떻게 다루나요?
  hintKo: 공유 캐시가 저장하면 안 되는 응답이 무엇인지 보세요.
  rubricKeywords:
  - 사용자별 응답은 private 또는 no-store
  - 'CDN 의 최소 TTL 같은 설정이 private·no-store 를 덮어쓰지 않는지 확인(예: CloudFront)'
  - Authorization 헤더가 있는 요청의 응답은 명시적 허용 없이 공유 캐시 저장 불가(RFC 9111)
  - 공통 부분과 개인 부분 분리(공통은 캐시, 개인은 API 로)
  - Set-Cookie 헤더만으로는 캐시가 막히지 않음
  modelAnswerKo: 사용자마다 다른 응답은 공유 캐시가 저장하면 다른 사용자에게 보일 수 있으므로 private 이나 no-store 로 표시합니다. 헤더만 믿지 말고 CDN 설정도 확인해야 합니다. CloudFront 는 캐시 정책의 최소 TTL 이 0 보다 크면 원본이 private·no-store·no-cache 를 보내도 그 시간만큼 캐시하므로, 개인화 경로에는 캐시를 끈 동작을 따로 둡니다. Set-Cookie 헤더가 있다는 것만으로는 캐시가 막히지 않으므로 세션 쿠키를 내려주는 응답에도 캐시 금지 지시를 붙입니다. RFC 9111 은 Authorization 헤더가 있는 요청의 응답을, 응답이 명시적으로 허용하지 않는 한 공유 캐시가 저장하지 못하게 합니다. 가장 흔한 설계는 페이지의 공통 부분은 CDN 에 캐시하고, 사용자별 부분은 로그인 후 별도 API 로 불러오는 것입니다. 세션 쿠키를 캐시 키에 넣어 사용자별로 캐시하는 방법은 한 사용자가 같은 페이지를 반복해서 보지 않는 한 적중률이 낮아 효과가 적습니다.
  maxScore: 10
---

## 문제

CDN 이 성능과 비용을 어떻게 개선하는지 설명하세요. HTTP Cache-Control 헤더의 주요 지시자와 재검증이 어떻게 동작하는지, CDN 캐시 키를 어떻게 설계해야 하는지, 콘텐츠를 바꿀 때 무효화와 버전이 붙은 파일 이름 중 무엇을 쓰는지도 말하세요.

## 해설

**CDN 의 역할**: 사용자 가까운 엣지에 응답을 캐시해 지연, 원본 부하, 전송 비용을 줄인다. CloudFront Origin Shield 처럼 엣지와 원본 사이에 캐시 계층을 하나 더 두면 여러 엣지의 미스가 모여 적중률이 오르고 원본 부하가 줄어든다. RFC 9111 은 캐시 미스 때 같은 요청 여러 개를 원본 요청 하나로 합치는 것(collapse requests)도 허용한다.

**Cache-Control** (RFC 9111)
| 지시자 | 의미 |
|---|---|
| `max-age=N` | N초 동안 신선함(모든 캐시) |
| `s-maxage=N` | 공유 캐시(CDN, 프록시)에만 적용, 공유 캐시에서는 max-age 보다 우선. 만료 뒤에는 재검증 없이 쓰지 않음 |
| `private` | 개인 캐시(브라우저)만 저장 가능 |
| `no-store` | 저장 금지 |
| `no-cache` | 저장은 되지만 사용 전에 재검증 필요 |

**재검증**: 응답의 `ETag` 를 다음 요청에 `If-None-Match` 로 보내고, 바뀌지 않았으면 원본이 본문 없는 304 Not Modified 를 준다. RFC 5861 의 `stale-while-revalidate` 는 만료된 응답을 잠시 쓰면서 뒤에서 재검증하게 한다.

**공유 캐시의 제한**: Authorization 헤더가 있는 요청의 응답은 응답이 명시적으로 허용하지 않는 한 공유 캐시에 저장하지 않는다(RFC 9111). 사용자별 응답은 `private` 또는 `no-store` 로 표시하고, CDN 설정도 확인한다. CloudFront 는 캐시 정책의 최소 TTL 이 0 보다 크면 이런 지시가 있어도 캐시하므로, 개인화 경로에는 캐시를 끈 동작을 둔다. Set-Cookie 헤더만으로는 캐시가 막히지 않는다.

**캐시 키**: 같은 객체인지 판단하는 기준이다. CloudFront 는 캐시 정책으로 키에 넣을 헤더·쿠키·쿼리 문자열을 정한다. 넣는 값이 많을수록 같은 콘텐츠가 여러 객체로 쪼개져 적중률이 떨어지므로 응답을 실제로 바꾸는 값만 넣는다. 반대로 응답을 바꾸는 값을 원본에 전달만 하고 키에서 빼면, 다른 표현이 같은 키로 잘못 재사용된다. HTTP 캐시는 `Vary` 로 선언된 요청 헤더의 값이 저장 당시 요청과 같을 때만 그 응답을 재검증 없이 쓴다(RFC 9111). 그래서 헤더 값마다 다른 응답이 따로 저장되어 Vary 가 사실상 캐시 키의 일부가 되고, 맞는 저장 응답이 없을 때 원본에 묻는다.

**갱신**: 엣지 캐시 무효화와 버전 파일 이름 중, 자주 바뀌는 파일은 버전 파일 이름을 권한다(CloudFront 문서). 무효화해도 브라우저나 회사 프록시 캐시에 옛 파일이 남을 수 있고, 버전 이름은 되돌리기 쉽고 무효화 비용이 없다.
