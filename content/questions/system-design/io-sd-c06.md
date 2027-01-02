---
id: io-sd-c06
topicId: system-design
sourceId: interview-original
type: concept
difficulty: intermediate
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
  - 'Gemini(gemini-4-carbon high) 3회: 1차 P0 3건(공유 버킷에서 노드 단위 카나리, Redis 축출 삭제가 복제본에도 전파됨, SRE 호출·티켓 규칙 분리)과 P1 반영. 2차에서 남은 P1(공식 출처 보강, 재시도 데드라인과 재시도 예산 구분, 키 만료 뒤 재시도 위험) 반영. 3차는 반영 확인만 해 8장 모두 VERDICT correct'
  - 'Codex(gpt-6.2-sol) 교차 리뷰 2회: 1차 P0 5건(요청 기반 예산과 시간 환산 구분, DynamoDB 정렬 키 충돌, 같은 DB 여도 결제사 승인 뒤 로컬 커밋 전 장애 등)과 P1 21건 반영, 2차 FIXED·PARTIAL 세부 보강'
  - 출처는 공식 문서(RFC, 벤더·프로젝트 문서, Google SRE 책) 기준. Stripe·Cloudflare 블로그는 그 회사 사례에만 씀. 원문 복제 의심 문장 없음
  at: '2026-12-31'
scopeRefs:
- sd-api
coreAnswerKo: 타임아웃이 나면 클라이언트는 요청이 처리됐는지 모르므로, 자동 재시도는 요청이 멱등하거나 첫 요청이 적용되지 않았음을 알 때 안전하다. HTTP에서 GET·PUT·DELETE는 정의상 멱등이고 POST는 아니다. 생성·결제 같은 POST는 클라이언트가 보낸 멱등 키(Idempotency-Key)로 같은 작업의 재요청을 알아보고 저장한 결과를 돌려줄 수 있다.
pitfalls:
- 멱등을 '응답이 매번 같다' 로 이해한다 (요청으로 의도한 효과가 한 번 보낸 것과 같다는 뜻)
- POST 도 재시도하면 된다고 생각해 중복 생성·중복 결제를 만든다
- 멱등 키를 재시도마다 새로 만들어 서버가 같은 작업으로 알아보지 못한다
- 같은 멱등 키에 다른 내용의 요청이 와도 첫 결과를 그대로 돌려준다
references:
- title: 'RFC 9110 HTTP Semantics §9.2.2: Idempotent Methods'
  url: https://www.rfc-editor.org/rfc/rfc9110
- title: 'RFC 5789: PATCH Method for HTTP'
  url: https://www.rfc-editor.org/rfc/rfc5789
- title: 'IETF draft-ietf-httpapi-idempotency-key-header: The Idempotency-Key HTTP Header Field (Internet-Draft)'
  url: https://datatracker.ietf.org/doc/html/draft-ietf-httpapi-idempotency-key-header
- title: 'Stripe API reference: Idempotent requests'
  url: https://docs.stripe.com/api/idempotent_requests
- title: 'Amazon Builders'' Library: Making retries safe with idempotent APIs'
  url: https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/
- title: 'Google AIP-158: Pagination'
  url: https://google.aip.dev/158
rubric:
  mustHave:
  - 멱등의 정의(요청으로 의도한 효과)
  - POST 에 멱등 키를 쓰는 방법
  criteria:
  - id: c1
    desc: 멱등의 정의(의도한 효과가 한 번과 같음)와 재시도에 왜 필요한지(타임아웃 시 결과를 모름)를 설명한다
    points: 3
    probeKo: "멱등성이란 무엇인지 한 문장으로 정의해 주세요. 요청을 다시 보낼 때 그게 없으면 무슨 일이 생기나요?"
  - id: c2
    desc: HTTP 메서드별 멱등성(GET·HEAD·PUT·DELETE 멱등, POST·PATCH 는 메서드 정의상 비멱등이지만 개별 요청은 멱등하게 설계 가능)을 정확히 말한다
    points: 3
    probeKo: "HTTP 메서드를 하나씩 놓고 각각 멱등인지 아닌지, 그 이유와 함께 말씀해 주시겠어요?"
  - id: c3
    desc: '멱등 키 재시도를 항목당 1점으로 설명한다: ① 클라이언트가 논리적 작업마다 고유 키를 만들고 재시도에 같은 키 재사용, ② 완료된 같은 키 재요청에 저장된 결과 반환, ③ 같은 키·다른 본문 거절, ④ 처리 중 중복 요청 제어(409·대기 등)와 키 보존 기간'
    points: 4
    probeKo: "멱등 키를 쓴다면 키는 누가 언제 만들고, 서버는 같은 키로 다시 온 요청을 상황별로 어떻게 처리하나요?"
  modelAnswerKo: 멱등하다는 것은 같은 요청을 여러 번 보냈을 때 서버에 의도한 효과가 한 번 보낸 것과 같다는 뜻입니다(RFC 9110). 응답이 같다는 뜻은 아니어서 같은 DELETE 를 두 번 보내면 두 번째는 404 일 수 있고, 요청마다 로그가 남는 것 같은 부수 효과도 상관없습니다. 타임아웃이 나면 클라이언트는 요청이 서버에서 처리됐는지 알 수 없으므로, 요청이 멱등하거나 첫 요청이 적용되지 않았음을 확인했을 때 자동 재시도가 안전합니다. RFC 9110 은 GET, HEAD 같은 안전한 메서드와 PUT, DELETE 를 멱등으로 정의하고, POST 와 PATCH 는 메서드 정의상 멱등하지 않습니다(PATCH 도 절대값 대입이나 조건부 요청으로 개별 요청을 멱등하게 보낼 수는 있습니다). 그래서 생성이나 결제 같은 POST 에는 클라이언트가 작업마다 고유한 멱등 키를 만들어 헤더로 보내고, 서버는 키별로 첫 요청의 결과를 저장했다가 같은 키의 재요청에 돌려줍니다. 같은 키에 다른 내용의 요청이 오면 키를 잘못 재사용한 것이므로 거절하고(IETF 초안은 422), 첫 요청이 아직 처리 중이면 충돌(409)로 응답합니다. 키를 얼마나 보존하고 어떤 응답을 재생할지는 API 가 정해 문서화합니다. 예를 들어 Stripe API v1 은 24시간 이상 지난 키를 지우고, 같은 키로 파라미터가 다른 요청이 오면 오류를 돌려줍니다.
followUps:
- id: io-sd-c06-f1
  order: 1
  promptMd: PUT 과 PATCH 중 어느 것이 멱등한가요? 같은 자원 갱신을 멱등하게 만들려면 어떻게 설계하나요?
  hintKo: '''값을 이것으로 바꿔라'' 와 ''값을 이만큼 바꿔라'' 의 차이를 보세요.'
  rubricKeywords:
  - PUT 은 전체 표현으로 교체 → 멱등
  - PATCH 는 정의상 비멱등(RFC 5789), 개별 요청은 멱등하게 보낼 수 있음
  - 절대값 지정은 멱등, 증분은 비멱등
  - 'If-Match 조건부 갱신: 첫 갱신 뒤 강한 ETag 가 바뀌어 재요청은 다시 적용되지 않음(412 또는 이미 적용됨을 알면 2xx)'
  - 412 만으로는 내 첫 요청 적용인지 남의 갱신인지 모름 → 증분은 멱등 키
  modelAnswerKo: PUT 은 자원을 보낸 표현으로 통째로 바꾸므로 여러 번 보내도 결과가 같아 멱등입니다. PATCH 는 변경 지시를 보내는 메서드라 정의상 멱등하지 않지만, 요청을 멱등하게 만들어 보낼 수는 있습니다(RFC 5789). '이름을 X 로' 처럼 절대값만 지정하면 여러 번 적용해도 같지만, '잔액에 100 을 더하라' 같은 증분 지시는 두 번 적용되면 결과가 달라집니다. 갱신을 멱등하게 만들려면 증분 대신 최종 값을 보내게 하거나, 자원의 ETag 를 If-Match 로 보내 조건부로 갱신합니다. 첫 갱신으로 표현이 바뀌면 강한 ETag 도 바뀌므로, 같은 요청의 재시도는 조건이 맞지 않아 다시 적용되지 않습니다. 서버는 412 Precondition Failed 를 돌려주거나, 같은 변경이 이미 적용됐음을 알 수 있으면 성공으로 응답할 수도 있습니다(RFC 9110 §13.1.1). 다만 412 만으로는 내 첫 요청이 적용돼 ETag 가 바뀐 것인지, 다른 클라이언트가 먼저 바꾼 것인지 알 수 없으므로, 증분 연산이 꼭 필요하면 POST 처럼 멱등 키를 붙입니다.
  maxScore: 10
- id: io-sd-c06-f2
  order: 2
  promptMd: 목록 API 에서 offset 기반 페이지네이션 대신 커서(page token) 방식을 권하는 이유는 무엇인가요?
  hintKo: 페이지를 넘기는 사이에 앞쪽에 새 항목이 끼어들면 어떻게 될지 생각해 보세요.
  rubricKeywords:
  - offset 은 중간 삽입·삭제 시 중복·누락
  - 큰 offset 은 DB 가 앞을 건너뛰느라 느림
  - 커서는 (정렬 키, 고유 ID) 기준으로 이어 읽기 + 그 순서의 인덱스
  - 토큰은 불투명(opaque)하게
  - page_size 변경은 반영, 나머지 인자는 유지(다르면 INVALID_ARGUMENT)
  modelAnswerKo: offset 방식은 페이지를 넘기는 사이에 앞쪽에 항목이 추가되거나 삭제되면 같은 항목을 두 번 보거나 건너뛰게 되고, offset 이 커질수록 DB 가 앞쪽 행을 건너뛰느라 느려집니다. 커서 방식은 마지막으로 본 항목의 (정렬 키, 고유 ID) 다음부터 읽으므로 이런 문제가 적고, 그 순서를 지원하는 인덱스가 있으면 앞쪽을 건너뛸 필요가 없습니다. Google 의 API 설계 지침 AIP-158 은 page_token 과 next_page_token 을 쓰고, 토큰은 사용자가 해석할 수 없는 불투명한 문자열이어야 한다고 합니다. 토큰 내부 구조가 API 계약이 되어 나중에 바꿀 수 없게 되기 때문입니다. 또 후속 페이지 요청에서 page_size 를 바꾸면 서버는 새 값을 따라야 하고, 필터·정렬 같은 나머지 인자는 처음과 같아야 하며 다르면 INVALID_ARGUMENT 를 돌려줍니다.
  maxScore: 10
- id: io-sd-c06-f3
  order: 3
  promptMd: 클라이언트는 멱등 키를 어떻게 만들고 언제 새로 만들어야 하나요?
  hintKo: 재시도와 새 작업을 구분하는 기준을 생각해 보세요.
  rubricKeywords:
  - 논리적 작업 하나에 키 하나(재시도는 같은 키)
  - '충돌 가능성이 매우 낮은 무작위 값(예: UUID v4)'
  - 개인정보·민감 정보를 키로 쓰지 않음
  - 진행 중 작업이 있으면 두 번 탭도 같은 키
  - 보존 기간 뒤엔 같은 키도 새 요청이 될 수 있어 재전송을 멈추고 원래 작업 결과 확인
  modelAnswerKo: 멱등 키는 논리적인 작업 하나에 하나를 만들고, 그 작업의 재시도에는 같은 키를 씁니다. 사용자가 결제 버튼을 두 번 눌렀더라도 진행 중인 작업이 있으면 같은 작업으로 보고 같은 키를 쓰며, 이전 작업이 끝난 뒤 다른 주문을 하면 새 키를 만듭니다. 값은 UUID v4 처럼 충돌 가능성이 매우 낮은 무작위 값으로 만들고, 이메일 같은 개인정보는 쓰지 않습니다. Stripe 문서도 민감한 데이터를 키로 쓰지 말라고 합니다. 키는 작업을 시작할 때 만들어 클라이언트에 저장해 두어야 앱이 재시작돼도 같은 키로 재시도할 수 있습니다. 결과를 모를 때 새 키로 재전송하면 언제든 중복이 될 수 있습니다. 서버의 보존 기간이 지나면 같은 키로 재시도해도 서버가 새 요청으로 처리할 수 있으므로, 그때는 자동 재전송을 멈추고 주문 조회처럼 원래 작업의 결과부터 확인합니다.
  maxScore: 10
---

## 문제

API 설계에서 멱등성(idempotency)이 무엇이고 왜 중요한지 설명하세요. HTTP 메서드별로 멱등성이 어떻게 다른지, 멱등하지 않은 생성·결제 요청을 안전하게 재시도하려면 어떻게 해야 하는지도 말하세요.

## 해설

**정의**: 같은 요청을 여러 번 보냈을 때 서버에 의도한 효과가 한 번 보낸 것과 같으면 멱등하다(RFC 9110 §9.2.2). 응답이 같을 필요는 없고, 서버가 요청마다 로그를 남기는 것 같은 부수 효과도 상관없다.

**왜 중요한가**: 요청을 보낸 뒤 타임아웃이 나면 클라이언트는 서버가 처리했는지, 처리하기 전에 실패했는지, 처리했는데 응답만 잃었는지 알 수 없다(Amazon Builders' Library, Making retries safe with idempotent APIs). 자동 재시도는 요청이 멱등하거나 첫 요청이 적용되지 않았음을 알 때 안전하다(RFC 9110 §9.2.2).

| 메서드 | 멱등 | 비고 |
|---|---|---|
| GET, HEAD, OPTIONS | 예 | 안전한 메서드(의도한 효과가 읽기 전용) |
| PUT | 예 | 보낸 표현으로 자원을 교체 |
| DELETE | 예 | 두 번째 응답은 404 일 수 있지만 의도한 효과는 같음 |
| POST | 아니오 | 생성·처리 요청. 서버가 멱등 키 같은 방식으로 멱등 동작을 제공할 수는 있음 |
| PATCH | 아니오 | 메서드 정의상 비멱등(RFC 5789 §2). 절대값 대입이나 조건부 요청(If-Match)으로 개별 요청을 멱등하게 보낼 수 있음 |

**멱등 키**: 클라이언트가 작업마다 고유한 키를 만들어 `Idempotency-Key` 헤더로 보낸다. IETF 초안(draft-ietf-httpapi-idempotency-key-header)이 이 헤더를 표준화하고 있다.
- 흔한 구현은 키별로 첫 요청의 결과를 저장하고 같은 키의 재요청에 돌려주는 것이다. 상태 코드와 본문을 그대로 재생하는 것은 Stripe API v1 이 문서화한 방식이고, 어떤 응답을 재생할지는 API 마다 정한다.
- 같은 키로 내용이 다른 요청이 오면 거절한다. 초안은 요청 본문의 지문(fingerprint)을 키와 함께 저장해 비교할 수 있다고 하고, 이때 422 를 권한다.
- 첫 요청이 아직 처리 중일 때 같은 키가 다시 오면 초안은 409 Conflict 를 권한다.
- 보존 기간과 재생 정책은 API 가 문서화한다. Stripe API v1 은 24시간 이상 지난 키를 지운다.
