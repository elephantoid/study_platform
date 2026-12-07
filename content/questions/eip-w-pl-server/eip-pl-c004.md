---
id: eip-pl-c004
topicId: eip-w-pl-server
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.2.2
reviewTarget:
  cardId: eip-pl-c005
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

API 는 무엇이며 REST API 의 원칙(자원·HTTP 메서드·무상태)과 응답 형식은 어떻게 되는가?

## 해설

**API(Application Programming Interface)** 는 프로그램이 다른 프로그램의 기능을 쓸 수 있게 정해 둔 호출 규약이다. 운영체제 API, 라이브러리 API, 웹 API 가 있다.

**REST** 는 웹 자원을 URI 로 표현하고 HTTP 메서드로 조작하는 아키텍처 스타일이다.

| 메서드 | 의미 | 예 |
|---|---|---|
| GET | 조회 | `GET /users/7` |
| POST | 대상 자원에 처리를 맡김(주로 새 항목 생성) | `POST /users` |
| PUT | 지정한 URI 의 자원을 전체 대체(없으면 생성) | `PUT /users/7` |
| PATCH | 일부 수정 | `PATCH /users/7` |
| DELETE | 삭제 | `DELETE /users/7` |

- **원칙**: 자원은 명사 URI 로, 행위는 메서드로 나타낸다. 각 요청에 필요한 정보를 모두 담아 서버가 이전 요청의 세션 맥락에 의존하지 않는다(**무상태**). 응답은 캐시 가능 여부를 밝혀야 한다. 계층화된 시스템, 일관된 인터페이스.
- **응답 형식**: 주로 JSON, 때로 XML.
- **상태 코드**: 2xx 성공(200 OK, 201 Created), 3xx 리다이렉트, 4xx 클라이언트 오류(400, 401 인증 필요, 403 권한 없음, 404 없음), 5xx 서버 오류(500, 503).
- GET·PUT·DELETE 는 **멱등**(같은 요청을 여러 번 보내도 서버에 미치는 의도된 효과가 한 번과 같다)이고, POST 는 멱등이 보장되지 않는다.
