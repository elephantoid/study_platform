---
id: eip-pl-c003
topicId: eip-w-pl-server
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.1.2.1
reviewTarget:
  cardId: eip-pl-c004
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서버 프로그램 구현 시 식별해야 하는 보안 취약성(주요 웹 취약점과 서버 측 대책)은 무엇인가?

## 해설

서버 프로그램은 외부 입력을 받아 DB·파일·운영체제와 상호작용하므로 다음 취약성을 먼저 식별한다.

| 취약성 | 서버 측 대책 |
|---|---|
| SQL 삽입 | PreparedStatement·ORM 의 매개변수 바인딩으로 쿼리와 입력을 분리, 바인딩할 수 없는 테이블·열 이름은 허용 목록 |
| XSS | 출력 이스케이프, 콘텐츠 보안 정책(CSP) |
| CSRF | CSRF 토큰, SameSite 쿠키 |
| 운영체제 명령어 삽입 | 셸 호출 회피, 허용 목록 |
| 파일 업로드·경로 조작 | 확장자·형식 검사, 웹 루트 밖 저장, 정규화한 최종 경로가 허용 디렉터리 안인지 확인 |
| 인증·세션 관리 미흡 | 로그인 시 세션 재발급, HTTPS, 쿠키 HttpOnly·Secure |
| 중요 정보 노출 | 오류 메시지 최소화, 전송·저장 암호화 |
| 서버 측 요청 위조(SSRF) | 서버가 대신 요청할 대상 주소를 허용 목록으로 제한 |

원칙: 클라이언트 검증은 편의일 뿐이고 **검증은 반드시 서버에서** 다시 한다. 기준은 OWASP Top 10 과 행정안전부 SW 보안약점 목록이다.
