---
id: io-sd-c11
topicId: system-design
sourceId: interview-original
type: concept
difficulty: intermediate
roles:
- mle
- rs
reviewTarget:
  cardId: io-sd-c06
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
- sd-api
coreAnswerKo: API는 사용자와의 계약이라 같은 주 버전 안에서는 하위 호환 변경만 한다. 필드·메서드 추가는 대체로 호환이지만 새 필수 요청 필드, 제거, 이름 변경(제거 후 추가와 같음), 타입·기본값·의미 변경은 깨는 변경이다. 깨야 하면 새 주 버전(v2)을 만들어 한동안 함께 운영하고, 지원 중단을 알린 뒤 사용량을 보며 종료한다. 클라이언트는 모르는 필드·enum 값을 견디게 짜고, protobuf 는 지운 필드 번호를 reserved 로 막는다.
pitfalls:
- 필드 이름만 바꾸는 것은 호환된다고 생각한다 (제거 후 추가와 같아 깨짐)
- 기존 요청에 새 필수 필드를 추가한다
- 응답 enum 에 새 값을 추가하면 모든 클라이언트가 문제없이 처리할 것이라 가정한다
- protobuf 필드 번호를 삭제 후 다른 필드에 다시 쓴다
- 기본값이나 동작 의미를 조용히 바꾼다
references:
- title: 'Google AIP-180: Backwards compatibility'
  url: https://google.aip.dev/180
- title: 'Google AIP-185: API Versioning'
  url: https://google.aip.dev/185
- title: 'Protocol Buffers docs: proto3 language guide (field numbers, reserved, unknown fields)'
  url: https://protobuf.dev/programming-guides/proto3/
- title: 'Protocol Buffers docs: ProtoJSON format (unknown fields)'
  url: https://protobuf.dev/programming-guides/json/
- title: 'RFC 9745: The Deprecation HTTP Response Header Field'
  url: https://www.rfc-editor.org/rfc/rfc9745
- title: 'RFC 8594: The Sunset HTTP Header Field (Informational)'
  url: https://www.rfc-editor.org/rfc/rfc8594
rubric:
  mustHave:
  - 호환·비호환 변경의 구분
  - 주 버전 전환과 지원 중단 절차
  criteria:
  - id: c1
    desc: 하위 호환 변경과 깨는 변경을 예와 함께 정확히 구분한다(추가 vs 제거·이름 변경·필수 필드·기본값·의미)
    points: 4
    probeKo: "어떤 변경은 기존 클라이언트를 깨뜨리고 어떤 변경은 안전한지, 구체적인 예를 여러 개 들어 주시겠어요?"
  - id: c2
    desc: '주 버전 분리·표기 전략(예: AIP-185 의 경로 /v1 이나 헤더 기반 버전, 같은 주 버전 안의 제자리 갱신)을 설명한다'
    points: 2
    probeKo: "새 버전을 따로 낸다면, 버전은 어디에 어떻게 표기하겠습니까?"
  - id: c3
    desc: 깨는 변경이 필요할 때의 이전 절차(병행 운영, 지원 중단 알림, 사용량 확인, 종료)를 설명한다
    points: 2
    probeKo: "옛 버전은 어떤 절차를 거쳐 종료하겠습니까?"
  - id: c4
    desc: '클라이언트 쪽 호환성(모르는 필드 무시, enum 의 모르는 값 처리)과 스키마 진화 규칙(예: protobuf 의 지운 필드 번호·이름 reserved)을 말한다'
    points: 2
    probeKo: "클라이언트 코드와 스키마 정의에서는 각각 어떤 규칙을 지켜야 호환성이 유지되나요?"
  modelAnswerKo: API 는 사용자가 그에 맞춰 코드를 짜고 배포하는 계약이므로, 같은 주 버전 안에서는 이미 짜인 클라이언트가 계속 동작하는 하위 호환 변경만 합니다. Google AIP-180 은 새 메서드, 메시지, 필드, enum 값의 추가는 대체로 허용하지만 조건을 둡니다. 기존 요청에 새 필수 필드를 넣으면 옛 클라이언트가 모두 실패하므로 안 되고, 클라이언트가 채우는 새 필드는 비어 있을 때 예전과 같은 동작을 해야 하며, 서버가 채우던 필드는 계속 채워야 합니다. 응답 enum 에 새 값을 넣으면 그 값을 모르는 클라이언트 코드가 오동작할 수 있어 미리 문서화하고 조심해야 하며, 클라이언트도 모르는 값을 기본 경로로 처리하게 짜야 합니다. 필드나 메서드의 제거는 깨는 변경이고, 이름 변경은 제거 후 추가와 같아서 역시 깨집니다. 타입 변경, 기본값 변경, 같은 필드의 의미 변경도 깨는 변경입니다. 깨야 한다면 새 주 버전을 만듭니다. AIP-185 는 주 버전을 REST 경로의 첫 부분(v1)에 두고 부 버전은 드러내지 않으며, 알파·베타 채널은 v1alpha, v1beta 처럼 표시하는 방식을 설명합니다. v1 과 v2 를 한동안 함께 운영하고, Deprecation 헤더(RFC 9745)로 폐기 예정(deprecated) 상태가 되는 시점을, Sunset 헤더(RFC 8594)로 응답이 멈출 예정 시각을 알리며(Sunset 시각은 Deprecation 시점보다 앞설 수 없음), v1 호출량을 고객별로 보면서 이전을 돕고 종료합니다. protobuf 를 쓴다면 지운 필드의 번호와 이름을 reserved 로 막아 다시 쓰지 않아야 하는데, 번호를 재사용하면 옛 데이터가 새 필드로 잘못 해석되기 때문입니다.
followUps:
- id: io-sd-c11-f1
  order: 1
  promptMd: 목록 API 가 원래 모든 항목을 한 번에 돌려주다가 page_size 와 페이지네이션을 추가하려 합니다. 무엇을 조심해야 하나요?
  hintKo: page_size 를 보내지 않는 옛 클라이언트가 무엇을 받게 되는지 보세요.
  rubricKeywords:
  - 새 필드가 비어 있을 때 예전 동작과 같아야 함
  - 기본 page_size 가 예전 반환량보다 작으면 옛 클라이언트는 결과가 다 왔다고 오해
  - next_page_token 을 모르는 클라이언트는 다음 페이지를 안 읽음
  - 처음부터 페이지네이션을 두는 것이 낫다
  - 깨는 변경이면 새 버전에서
  modelAnswerKo: AIP-180 이 드는 예입니다. 옛 클라이언트는 page_size 를 보내지 않고 next_page_token 도 모르므로, 기본 page_size 가 예전에 돌려주던 양보다 작으면 첫 페이지만 받고 결과가 전부라고 잘못 판단합니다. 그래서 새 필드가 비어 있을 때 예전과 같은 동작을 유지해야 하는데, 모든 항목을 한 번에 주는 동작을 계속 유지하기는 어렵습니다. 그래서 목록 API 에는 처음부터 페이지네이션을 넣는 것이 낫고, 이미 늦었다면 이 변경을 깨는 변경으로 보고 새 버전에서 도입합니다.
  maxScore: 10
- id: io-sd-c11-f2
  order: 2
  promptMd: v1 을 종료하고 v2 로 옮기는 절차를 설계하세요.
  hintKo: 누가 아직 v1 을 쓰고 있는지 알아야 종료할 수 있습니다.
  rubricKeywords:
  - v2 출시 후 v1 과 병행 운영
  - Deprecation(지원 중단 시점, 과거·미래 모두 가능, 계속 동작)·Sunset(종료 예정 시각) 헤더와 문서로 일정 공지
  - 고객별 v1 호출량 측정·연락
  - 이전 가이드·변환 도구 제공
  - 종료 전 짧은 차단 시험(brownout)은 선택, 미리 공지하고 바로 멈출 수 있게
  - 종료일 이후 명확한 오류
  modelAnswerKo: v2 를 내놓은 뒤 v1 과 함께 운영합니다. v1 응답에 폐기 예정(deprecated) 상태가 되는 시점을 알리는 Deprecation 헤더(RFC 9745)와 응답이 멈출 예정 시각을 알리는 Sunset 헤더(RFC 8594)를 붙이고, 문서와 공지로 일정을 알립니다. Deprecation 은 '새로 쓰지 말고 옮기라' 는 신호일 뿐 그 시점에 API 가 멈추지는 않으며, Sunset 시각은 Deprecation 시점보다 앞설 수 없습니다. 고객별로 v1 호출량을 측정해 많이 쓰는 고객에게 직접 연락하고, 이전 가이드나 필드 변환 도구를 제공합니다. 종료일이 가까워지면 짧은 시간 동안 v1 을 일부러 막아 아직 이전하지 않은 클라이언트를 드러내는 방법을 쓰기도 하는데, 그 클라이언트의 서비스를 실제로 멈추게 하므로 미리 공지하고 문제가 크면 바로 멈출 수 있게 합니다. 종료 뒤에는 v1 요청에 이유와 이전 방법을 담은 명확한 오류를 돌려줍니다.
  maxScore: 10
- id: io-sd-c11-f3
  order: 3
  promptMd: protobuf 메시지에서 필드를 지울 때 왜 필드 번호를 reserved 로 막아야 하나요?
  hintKo: 옛 버전 프로그램이 새 메시지를 읽는 경우를 생각해 보세요.
  rubricKeywords:
  - wire 형식은 필드 번호로 식별, 이름은 안 실림
  - 번호를 재사용하면 옛 데이터가 새 필드로 잘못 해석
  - 파싱 오류·데이터 손상·개인정보 노출 위험
  - 지운 번호와 이름을 reserved 로 선언
  - 바이너리 파싱은 모르는 필드를 보존, ProtoJSON 파서는 기본적으로 거부
  modelAnswerKo: protobuf 의 wire 형식은 필드 이름이 아니라 번호로 값을 식별합니다. 지운 필드의 번호를 다른 필드에 다시 쓰면, 옛 형식으로 저장된 데이터나 옛 프로그램이 보낸 메시지가 새 필드의 값으로 잘못 해석됩니다. protobuf 문서는 이 경우 파싱 오류, 데이터 손상, 개인정보 노출까지 생길 수 있다고 경고합니다. 그래서 지운 필드의 번호와 이름을 reserved 로 선언해 컴파일러가 재사용을 막게 합니다. 반대로 새 필드를 추가하면 옛 프로그램은 바이너리 형식에서 그것을 모르는 필드로 보존하고 넘어가므로 wire 형식으로는 호환됩니다. 다만 ProtoJSON 은 모르는 필드를 보존하지 않고 파서가 기본적으로 거부하므로, JSON 으로 주고받는 옛 클라이언트는 새 필드에서 파싱 오류가 날 수 있습니다.
  maxScore: 10
---

## 문제

공개 API 를 운영하면서 기능을 바꿔야 합니다. 어떤 변경이 기존 클라이언트를 깨뜨리고 어떤 변경은 안전한지 구분하고, 깨는 변경이 꼭 필요할 때 버전을 어떻게 나누고 옛 버전을 어떻게 종료할지 설명하세요. 클라이언트와 스키마(JSON, protobuf 등) 쪽에서 호환성을 위해 지킬 규칙도 말하세요.

## 해설

**하위 호환과 깨는 변경** (Google AIP-180)
| 변경 | 판정 | 비고 |
|---|---|---|
| 새 메서드·메시지·선택 필드 추가 | 대체로 호환 | 비어 있을 때 예전과 같은 동작이어야 함 |
| 응답 enum 에 새 값 추가 | 주의 | 클라이언트가 모르는 값을 잘 처리하지 못할 수 있어 문서화 |
| 기존 요청에 새 필수 필드 | 깨짐 | 옛 클라이언트가 보내지 않음 |
| 필드·메서드 제거 | 깨짐 | |
| 이름 변경 | 깨짐 | 제거 후 추가와 같음. 새 이름을 추가하고 옛 이름은 유지 |
| 타입 변경, 기본값 변경, 의미 변경 | 깨짐 | 서버가 채우던 필드도 계속 채워야 함 |

**버전 표기** (AIP-185): 주 버전을 REST 경로의 첫 부분(`/v1/...`)에 둔다. 부·패치 버전은 드러내지 않고 같은 주 버전 안에서 제자리 갱신한다. 안정성 채널은 `v1alpha`, `v1beta`, `v1` 로 표시하고, 베타는 안정 버전 기능의 상위 집합이다.

**이전 절차**
1. 새 주 버전(v2)을 내고 v1 과 병행 운영한다.
2. Deprecation 헤더(RFC 9745)로 폐기 예정 상태가 되는 시점을(그 뒤에도 동작은 함), Sunset 헤더(RFC 8594)로 응답이 멈출 예정 시각을 알리고 문서로도 공지한다. Sunset 은 Deprecation 보다 앞설 수 없다.
3. 고객별 v1 호출량을 측정하고 연락·이전 도구를 제공한다.
4. 종료 후 v1 요청에는 이유와 이전 방법을 담은 오류를 준다.

**클라이언트와 스키마 규칙**
- 호환성은 wire(직렬화 형식), 소스(생성 코드), 의미(동작) 측면으로 나눠 본다. 예: 메시지 정의를 필드 변경 없이 같은 패키지의 다른 proto 파일로 옮기는 것은 wire 호환이지만 생성 코드의 import 경로가 바뀌어 일부 언어에서 소스 호환이 깨진다(AIP-180).
- 클라이언트는 모르는 필드를 무시하고 enum 의 모르는 값을 기본 경로로 처리하도록 짠다. protobuf 바이너리 파싱은 모르는 필드를 보존하지만, ProtoJSON 파서는 기본적으로 모르는 필드를 거부한다(무시 옵션은 구현이 제공할 수 있음). 그래서 옛 스키마의 JSON 클라이언트가 남아 있으면 새 필드를 바로 내보내지 않는다(protobuf JSON 문서).
- protobuf 필드 번호는 재사용하지 않는다. 지운 필드의 번호와 이름은 `reserved` 로 막는다. 재사용하면 디코딩이 모호해져 데이터 손상이나 개인정보 노출이 생길 수 있다.
