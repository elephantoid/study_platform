# API — Rust 백엔드 (`server/`)

콘텐츠 API + 단일 사용자 복습(FSRS) API. 서버는 시작할 때 `content/` 를 한 번 읽어 `content/schema.json` 과 계약 규칙으로 검증하고 메모리에 올린다. 요청 처리 중에는 콘텐츠 파일을 읽지 않는다. 복습 상태만 SQLite 파일(`STUDY_DB_PATH`)에 쓴다 (§4).

- 근거: `docs/CONTRACT.md` §3·§3.1·§4, `content/schema.json`, `docs/GRADER.md`
- 타입 이름과 필드는 CONTRACT §4 의 TypeScript 타입을 따른다. JSON 은 camelCase.
- 범위: 콘텐츠 조회, FSRS 복습(§4), 모의면접(§6). 로그인·계정은 없다: **혼자 쓰는 앱이라 사용자는 하나다** (주인 결정 2026-12-01). 답안 채점 호출은 아직 없다 (§5·§7).

## 1. 공통

| 항목 | 값 |
|---|---|
| 기본 주소 | `http://127.0.0.1:8080` (컨테이너는 `0.0.0.0:8080`) |
| 형식 | `application/json; charset=utf-8`. 모든 응답에 `X-Content-Type-Options: nosniff` |
| 인증 | 없음. 단, `STUDY_API_TOKEN` 을 설정하면 모든 `POST`(`/api/review/{id}`, `/api/attempts`)에 `Authorization: Bearer <token>` 이 필요하다 (§4.5) |
| 정렬 | 카드는 `id` 오름차순. 응답이 실행마다 같다 |

### 1.1 오류 형식 (CONTRACT §4)

```json
{ "error": { "code": "CARD_NOT_FOUND", "message": "card 'x' not found" } }
```

| HTTP | code | 언제 |
|---|---|---|
| 400 | `INVALID_ID` | 경로의 카드 id 가 `^[a-z0-9]+(-[a-z0-9]+)*$`(최대 80자)가 아님. `../` 같은 경로 문자는 여기서 걸린다 |
| 400 | `INVALID_QUERY` | 모르는 쿼리 파라미터, 허용되지 않는 값, 없는 topic·source, `limit` 범위 밖 |
| 400 | `INVALID_BODY` | 요청 본문이 JSON 이 아니거나, 필드가 빠졌거나 모르는 필드가 있거나, 값이 범위 밖 (`rating` 1–4) |
| 401 | `UNAUTHORIZED` | `STUDY_API_TOKEN` 이 설정됐는데 쓰기 요청에 맞는 Bearer 토큰이 없다. `WWW-Authenticate: Bearer` 동반 |
| 404 | `CARD_NOT_FOUND` | 형식은 맞지만 없는 카드 |
| 404 | `MOCK_SESSION_NOT_FOUND` | 없는 모의면접 세션 (id 가 양의 정수가 아닌 경우 포함, §6) |
| 404 | `AI_SESSION_NOT_FOUND` | 없는 AI 면접 세션 (id 가 양의 정수가 아닌 경우 포함, §8.3) |
| 404 | `NOT_FOUND` | 없는 경로 |
| 405 | `METHOD_NOT_ALLOWED` | 그 경로가 받지 않는 메서드 |
| 409 | `MOCK_POOL_EMPTY` · `MOCK_SESSION_FINISHED` · `MOCK_ALREADY_ANSWERED` · `MOCK_NOTHING_ANSWERED` | 모의면접 세션 상태와 맞지 않는 쓰기 (§6) |
| 409 | `AI_SESSION_GRADED` · `AI_SESSION_DONE` · `AI_SESSION_OPEN` · `AI_SESSION_CHANGED` · `AI_NOTHING_ANSWERED` | AI 면접 세션 상태와 맞지 않는 쓰기 (§8.3) |
| 413 | `PAYLOAD_TOO_LARGE` | 요청 본문이 1 KiB 초과 (AI 답 라우트만 16 KiB, §8.3) |
| 429 | `AI_BUSY` | 로컬 모델 호출이 하나 돌고 하나 기다리는 중 (§8) |
| 415 | `UNSUPPORTED_MEDIA_TYPE` | 본문이 있는 요청의 `Content-Type` 이 `application/json` 이 아님 |
| 500 | `STORAGE_ERROR` | DB 읽기·쓰기 실패. 원인은 서버 로그에만 남긴다 |
| 502 | `AI_BAD_OUTPUT` | 로컬 모델 답이 잘렸거나 JSON 스키마에 맞지 않는다. 점수를 만들지 않는다 (§8) |
| 503 | `AI_UNAVAILABLE` | Ollama 가 꺼졌거나 모델이 없거나 클라우드 모델이다. 화면은 자가평가로 진행한다 (§8) |
| 504 | `AI_TIMEOUT` | 로컬 모델 호출 시간 초과 (턴 60 s, 채점·판독 180 s). 점수를 만들지 않는다 (§8) |

`message` 는 요청의 무엇이 틀렸는지만 말한다. 파일 경로, 내부 상태, 스택은 넣지 않는다.

### 1.2 시작 시 검증 (fail closed)

콘텐츠가 하나라도 잘못되면 서버는 뜨지 않고 모든 오류를 로그에 남긴 뒤 종료 코드 1로 끝난다. 검사 항목은 `pipeline/study_pipeline/check.py` 와 같다.

- `content/schema.json` (Draft 2020-12) 로 `sources.yaml`·`topics.yaml`·노트·문항 frontmatter 검증. `format` 은 Python 쪽과 같게 검사하지 않는다 (두 검사기가 같은 결과를 내야 한다)
- 파일 이름 = `id`, id 중복 금지, `topicId`·`sourceId`·`reviewTarget.noteId`·`reviewTarget.segmentId`·`reviewTarget.cardId`(다른 concept 카드) 참조 무결성, `concept`·`mcq` 의 `## 해설` 필수 (구간은 `pipeline/manifests/videos.json`)
- 본문은 `## 문제` 로 시작하고 `concept` 은 `## 해설` 필수, `link_only` 본문 600자 이하, `summary_link` 는 `segmentId` 필수
- 스키마가 표현하지 못하는 계약: `followUps[].id = <cardId>-f<order>`, order 1·2·3 한 번씩 (CONTRACT §3, §4), `answerIndex < choices.length`
- `content/` 안의 심볼릭 링크는 오류. 파일당 1 MiB 상한
- `hidden` 이 있는 문항(CONTRACT §3)은 위 검사를 똑같이 거친 뒤 메모리에 올리지 않는다. 그래서 `GET /api/cards` 목록·`total`, `GET /api/cards/{id}`(`404 CARD_NOT_FOUND`), 복습 큐·통계, 토픽 `cardCounts` 어디에도 나오지 않는다. 숨기기 전에 쌓인 복습 기록은 지우지 않고 무시한다(콘텐츠에서 빠진 카드와 같다)
- 면접 트랙 카드(`scopeRefs`, CONTRACT §3.6)는 `videos.json` 옆의 `interview/bigtech-2027.json` 과 맞춘다: 모든 ref 가 manifest 에 있고, `topicId` 가 첫 ref 영역의 `cardTopics` 안이고, `## 해설`(깊은 답)이 있고, 설계 사례(`template: design`) open 카드는 `### 요구사항`·`### 추정`·`### 설계`·`### 병목`·`### 트레이드오프` 를 모두 갖고, `coding` 블록은 `template: pattern` 주제에만 있다. manifest 가 없으면 `scopeRefs` 카드는 모두 오류다
- 자막 12단어 복사 검사는 하지 않는다. 원본 자막이 레포에 없어서다. `ingest check` 가 맡는다

## 2. 엔드포인트

### `GET /api/health`

```json
{ "status": "ok", "version": "0.1.0", "cards": 385 }
```

### `GET /api/topics`

`content/topics.yaml` 전체. `cardCounts` 는 그 토픽과 모든 하위 토픽의 카드 수다.

```json
{ "items": [
  { "id": "cs-core", "name": "CS 기초", "roles": { "mle": 2, "rs": 1, "agent": 2, "ds": 1 },
    "cardCounts": { "concept": 250, "quiz": 0 } },
  { "id": "algorithm", "name": "알고리즘", "parentId": "cs-core", "roles": { "mle": 2, "rs": 1, "agent": 2, "ds": 1 },
    "cardCounts": { "concept": 37, "quiz": 0 } }
] }
```

### `GET /api/cards`

카드 목록. 모든 파라미터는 선택이고 AND 로 묶인다.

| 파라미터 | 값 | 의미 |
|---|---|---|
| `type` | `concept` \| `quiz` \| `open` \| `mcq` | **개념 카드와 퀴즈 카드의 구분.** `concept` = 개념 카드(문제 + 해설). `quiz` = `open` + `mcq` (답을 내고 채점받는 카드) |
| `topic` | topic id | 카테고리. 상위 토픽을 주면 하위 토픽 카드까지 포함 (`cs-core` → `algorithm`, `network`, …) |
| `source` | source id | `content/sources.yaml` 의 출처 (`boost-ai-tech-interview`, `cs329z-2026au`, …) |
| `difficulty` | `basic` \| `intermediate` \| `advanced` | 난이도 |
| `role` | `mle` \| `rs` \| `agent` \| `ds` \| `eip` | 직무 태그 (`eip` = 정보처리기사 필기 트랙) |
| `standard` | `<examStandard>[,<examStandard>…]` (예: `eip-w-2027`) | 출제기준(쉼표로 여러 개). 그중 하나라도 태그(`examStandards`)로 가진 카드만 남긴다. 면접 카드는 빠진다. 알려진 값은 `pipeline/manifests/exams/` 의 manifest 다 (CONTRACT §3.2) |
| `status` | `draft` \| `reviewed` \| `published` | 검수 상태. 지금 콘텐츠는 전부 `draft` |
| `limit` | 1–200, 기본 50 | 페이지 크기. 범위 밖이면 400 |
| `offset` | 0 이상, 기본 0 | 건너뛸 개수 |

```json
{ "items": [
  { "id": "cme295-2025au-l01-q01", "type": "open", "topicId": "machine-learning",
    "sourceId": "cme295-2025au", "difficulty": "basic", "roles": ["mle", "ds", "rs"],
    "status": "draft", "promptMd": "감성 분류 같은 …", "hasFollowUps": false }
], "total": 22, "limit": 50, "offset": 0 }
```

`total` 은 필터를 적용한 전체 개수다 (페이지 크기와 무관).

### `GET /api/cards/{id}`

카드 하나. CONTRACT §4 `QuestionView` 의 상위 집합이다. 추가 필드는 `sourceId`, `roles`, `status`, `explanationMd`, `modelAnswerKo`.

| 필드 | 있을 때 | 내용 |
|---|---|---|
| `id`, `topicId`, `sourceId`, `type`, `difficulty`, `roles`, `status` | 항상 | frontmatter 값 |
| `promptMd` | 항상 | 본문의 `## 문제` 구간 |
| `explanationMd` | `concept`, 면접 트랙 카드(모든 유형) | 본문의 `## 해설` 이후 전부 (원문의 `##` 소제목 포함). 면접 카드에서는 깊은 답이다 |
| `choices` | `mcq` | 보기. `answerIndex` 는 내보내지 않는다 (CONTRACT §4 와 같다. 채점 API 가 판정) |
| `modelAnswerKo` | `open` | `rubric.modelAnswerKo`. GRADER R2: draft 문항은 AI 채점 대신 모범답안을 보여준다. UI 는 풀이 전에는 숨긴다 |
| `reviewTarget` | 항상 | `{ noteId?, segment?: { id, lectureId, videoId, startSec }, cardId? }`. 오답 시 이동할 곳. 구간은 manifest 에서 풀어 준다. `cardId` = 개념 카드 (eip, CONTRACT §3.2) |
| `attribution` | 항상 | `{ sourceId, license, reuse, attribution, url }`. **출처·라이선스·원본 링크.** `url` 은 개념 노트 원문(`canonicalUrl`) → 강의 구간(`https://www.youtube.com/watch?v=<videoId>&t=<startSec>s`) → 출처 URL 순으로 정한다 |
| `interview` | 면접 트랙 카드(`scopeRefs`) | `{ scopeRefs, domain, coreAnswerKo, pitfalls, references: [{title, url}], coding?, template? }`. `domain`·`template` 은 첫 ref 의 manifest 값. UI 는 `modelAnswerKo` 처럼 답을 공개한 뒤에만 보인다 |
| `followUps` | 꼬리질문이 있는 카드 | **꼬리질문** `FollowUpItem` 정확히 3개, `order` 1→3 순. 각 `id` = `<cardId>-f<order>` |

`rubric`(채점 기준·감점 항목)은 서버에만 둔다. 채점 결과(`GradeResult.criteria`)로만 나간다. 예외(2026-12-10): 모델 채점이 생기기 전까지 웹의 서술형 자가 채점이 답안 제출 뒤 Server Action `revealRubric` 으로 `mustHave`·`criteria`·`deductions` 를 받는다(카드 응답·초기 페이지 데이터에는 여전히 없다, `lib/content/self-grade.ts`).

```json
{
  "id": "boost-algo-004", "topicId": "algorithm", "sourceId": "boost-ai-tech-interview",
  "type": "concept", "difficulty": "intermediate", "roles": ["mle", "agent"], "status": "draft",
  "promptMd": "…", "explanationMd": "…",
  "reviewTarget": { "noteId": "boost-algo-index" },
  "attribution": { "sourceId": "boost-ai-tech-interview", "license": "MIT", "reuse": "verbatim",
    "attribution": "© boost-devs, MIT License", "url": "https://github.com/boost-devs/ai-tech-interview/…" },
  "followUps": [
    { "id": "boost-algo-004-f1", "order": 1, "promptMd": "…", "hintKo": "…",
      "rubricKeywords": ["O(Nk)", "…"], "modelAnswerKo": "…", "maxScore": 10 },
    { "id": "boost-algo-004-f2", "order": 2, "…": "…" },
    { "id": "boost-algo-004-f3", "order": 3, "…": "…" }
  ]
}
```

## 3. 설정 (환경변수)

| 변수 | 기본값 | 내용 |
|---|---|---|
| `STUDY_CONTENT_DIR` | `content` | `schema.json`·`sources.yaml`·`topics.yaml`·`notes/`·`questions/` 가 있는 디렉터리 |
| `STUDY_PRIVATE_CONTENT_DIR` | `$HOME/.local/share/study-platform/private` | 비공개 오버레이(`questions/` 만). 없으면 건너뛴다. 오버레이 카드는 비공개 라이선스(`Self-Owned`·`Third-Party-Private`) 출처만, 공개 카드는 그 출처 금지, id 중복 금지. 기출 카드(`past-exam`)는 `pastExam` 필수, 출처별 정답이 갈리면 `resolution` 필수, `pastExam` 은 응답에 없다(CONTRACT §3.5). 오류 위치는 `private:` 로 시작한다 (`docs/EXAMS_FINANCE.md` §10) |
| `STUDY_MANIFEST_PATH` | `pipeline/manifests/videos.json` | 강의 구간 manifest (CONTRACT §3.1 정본) |
| `HOST` | `127.0.0.1` | 바인드 주소. 컨테이너 이미지는 `0.0.0.0` |
| `PORT` | `8080` | |
| `RUST_LOG` | `info` | `tracing` 필터 (예: `info,tower_http=debug`) |
| `STUDY_DB_PATH` | `data/study.db` | 복습 상태 SQLite 파일. 상위 디렉터리가 없으면 만든다. 컨테이너 이미지는 `/data/study.db` (볼륨) |
| `STUDY_NEW_CARDS_PER_DAY` | `20` | 하루에 처음 보여 줄 새 카드 수 (0–1000). 큐 요청의 `newLimit` 이 이 요청만 덮어쓴다 |
| `STUDY_UTC_OFFSET` | `+09:00` | "오늘"의 경계(자정)를 정하는 고정 UTC 오프셋 `±HH:MM`. 서머타임은 다루지 않는다 |
| `STUDY_API_TOKEN` | (없음) | 설정하면 쓰기 요청에 Bearer 토큰 필수. 16자 이상. 비우면 꺼진다 (§4.5). **AI 라우트(§8)는 이 값이 있을 때만 생긴다** |
| `STUDY_LLM_URL` | `http://127.0.0.1:11434` | Ollama. `http` 만, 호스트는 `127.0.0.1`·`localhost`·`[::1]`·`host.docker.internal` 만. 그 밖이면 기동 실패 (§8.1) |
| `STUDY_LLM_MODEL` | `gemma4:12b` | Ollama 모델 이름. `cloud` 가 들어간 이름은 기동 실패 |
| `STUDY_STT_URL` | `http://127.0.0.1:8178` | whisper.cpp `whisper-server`. 규칙은 `STUDY_LLM_URL` 과 같다 |
| `STUDY_STT_PATH_SECRET` | (없음) | `whisper-server --request-path` 의 비밀 경로 (16자 이상 `[A-Za-z0-9_-]`). 없으면 음성 입력이 꺼진다 |
| `STUDY_AI_READINESS` | `0` | `1`·`true` 면 준비도(§6)가 자가 점수 대신 AI 채점 점수를 센다 (오너 결정 11 게이트를 통과한 뒤에만 켠다, §8.3). AI 라우트가 없으면 무시된다 |

기본값은 레포 루트에서 실행한다고 가정한다 (`make -f mk/rust.mk server-run`). 시크릿은 `STUDY_API_TOKEN`·`STUDY_STT_PATH_SECRET` 이고 로그·오류 메시지·`Debug` 에 찍지 않는다.

## 4. 복습 (FSRS)

PLAN M3 완료 기준: 카드 10개를 평가하면 `ReviewCard.due` 가 FSRS 규칙대로 갱신된다. 단위 테스트는 `server/src/review/fsrs.rs`, HTTP 통합 테스트는 `server/tests/review.rs`.

### 4.1 저장 (SQLite)

- 파일 하나(`STUDY_DB_PATH`). 서버가 시작할 때 열고 `PRAGMA user_version` 으로 마이그레이션을 순서대로 적용한다. 실패하면 뜨지 않는다 (fail closed). WAL 모드
- **DB 에는 사용자 상태만 둔다.** 카드 본문·메타데이터는 계속 `content/` 에서 읽고, DB 행은 카드 id 로만 참조한다. `content/` 에서 사라진 카드의 행은 남지만 큐·통계에서 빠진다
- 단일 인스턴스 전제: 연결 하나를 뮤텍스로 감싸 쓴다. 서버를 2개 이상 띄우거나 네트워크 파일시스템(NFS)에 DB 를 두지 않는다 (SQLite 잠금이 보장되지 않는다)
- SQL 은 전부 파라미터 바인딩(`?1`). 요청 값으로 SQL 문자열을 만들지 않는다

| 테이블 | 행 | 열 |
|---|---|---|
| `review_card` | 카드당 1행 (처음 평가할 때 생김) | `card_id` PK, `state` 0 new·1 learning·2 review·3 relearning, `due`, `stability`, `difficulty`, `elapsed_days`, `scheduled_days`, `reps`, `lapses`, `last_review` |
| `review_log` | 평가 1번당 1행 (지우지 않는다) | `id`, `card_id`, `rating` 1–4, `state_before`, `state_after`, `elapsed_days`, `scheduled_days`, `stability`, `difficulty`, `due`(평가 후), `reviewed_at`. 나중에 오답 모음은 `rating = 1` 행으로 만든다 |
| `mock_session` | 모의면접 세션 1회당 1행 (마이그레이션 2, §6) | `id`, `domain`, `seed`, `time_limit_sec`(선택, 60–14400), `started_at`, `finished_at`(끝내기 전 NULL) |
| `mock_item` | 세션의 출제 카드 1장당 1행 | `session_id`, `position`(0부터), `card_id`. `(session_id, card_id)` 유일 |
| `mock_answer` | 세션의 카드 1장당 최대 1행 | `session_id`, `card_id`(그 세션의 `mock_item` 이어야 한다), `self_score` 1–4, `elapsed_sec` 0–86400, `answered_at` |

시각은 UTC 유닉스 밀리초 정수로 저장하고 API 에는 RFC 3339(`2026-12-01T03:00:00Z`)로 낸다. 평가 시각은 서버 시계다. 클라이언트가 보낸 시각은 받지 않는다.

### 4.2 스케줄러

[`rs-fsrs`](https://github.com/open-spaced-repetition/rs-fsrs) 1.2.1 (open-spaced-repetition 공식, MIT). FSRS-5, 가중치 19개 기본값, `request_retention` 0.9, 최대 간격 36500일, 단기 학습 단계 켬, fuzz 끔 (같은 입력 → 같은 일정. 테스트가 결정적이다).

| 상태 | Again | Hard | Good | Easy |
|---|---|---|---|---|
| new | +1분, learning | +5분, learning | +10분, learning | FSRS 간격(일), review |
| learning·relearning | +5분 | +10분 | FSRS 간격, review | FSRS 간격(Good+1일 이상), review |
| review | relearning, lapses+1 | FSRS 간격 | FSRS 간격 | FSRS 간격 |

### 4.3 "오늘"과 큐

- 오늘 = `STUDY_UTC_OFFSET` 기준 자정부터 다음 자정까지
- **복습할 카드(due)**: `review` 상태는 due 가 오늘 안이면(이미 지났거나 오늘 자정 전), `learning`·`relearning` 은 due 가 지금 이전이면. 학습 단계(분 단위)는 시간이 돼야 다시 나온다
- **새 카드**: 상태 행이 없는 카드. 하루 한도 = `newLimit`(없으면 `STUDY_NEW_CARDS_PER_DAY`) − 오늘 처음 평가한 새 카드 수. id 오름차순 (`role` 이 있으면 아래 정렬 참고)
- **draft 규칙**: 카드는 `/api/cards` 와 같은 범위(모든 status)를 쓴다. draft 는 숨기지 않고 `status` 로 내보내 UI 가 배지를 단다
- 개념·퀴즈 구분: 모든 항목에 `type` 이 있고, 쿼리 `type=concept|quiz|open|mcq` 로 거른다

### `GET /api/review/queue`

| 파라미터 | 값 | 의미 |
|---|---|---|
| `limit` | 1–200, 기본 20 | 돌려줄 항목 수 (due 먼저, 그다음 새 카드) |
| `newLimit` | 0–1000 | 이 요청의 새 카드 하루 한도. 없으면 `STUDY_NEW_CARDS_PER_DAY` |
| `type` | `concept` \| `quiz` \| `open` \| `mcq` | 카드 종류 |
| `topic` | topic id | 하위 토픽 포함 |
| `role` | `mle` \| `rs` \| `agent` \| `ds` \| `eip` | 직무·시험 트랙 태그 (`eip` 만 주면 정보처리기사 카드만) |
| `standard` | `<examStandard>[,…]` | `GET /api/cards` 와 같다 |

```json
{
  "items": [
    { "questionId": "boost-algo-004", "type": "concept", "topicId": "algorithm", "status": "draft",
      "state": "review", "due": "2026-11-30T23:10:00Z" },
    { "questionId": "boost-algo-005", "type": "concept", "topicId": "algorithm", "status": "draft",
      "state": "new", "due": null }
  ],
  "dueCount": 1, "newCount": 19, "laterToday": 2, "newLimit": 20, "day": "2026-12-01"
}
```

정렬: due 항목은 `due` 오름차순(같으면 id), 새 카드는 id 오름차순. 단 `role` 이 있으면 새 카드는 그 직무의 토픽 가중치(`topics.yaml`) 내림차순, 같은 가중치 안에서 id 오름차순이다(직무 큐가 핵심 토픽부터 나온다). `dueCount`·`newCount` 는 `limit` 과 무관한 전체 개수다. `laterToday` = 오늘 안에 학습 단계가 끝나 다시 나올 카드 수.

### `POST /api/review/{id}`

본문 `{ "rating": 1 | 2 | 3 | 4 }` (Again·Hard·Good·Easy). `Content-Type: application/json`, 1 KiB 이하, 모르는 필드 거부. `STUDY_API_TOKEN` 이 있으면 Bearer 토큰 필수.

```json
{ "questionId": "boost-algo-004", "rating": 3, "state": "review", "nextDue": "2026-12-05T03:00:00Z",
  "scheduledDays": 4, "stability": 3.17, "difficulty": 5.28, "reps": 2, "lapses": 0,
  "lastReview": "2026-12-01T03:00:00Z" }
```

카드 상태 갱신과 로그 추가는 한 트랜잭션이다. 같은 평가를 두 번 보내면 두 번 반영된다 (멱등이 아니다. 단일 사용자라 UI 가 중복 클릭을 막는다).

### `GET /api/review/{id}`

카드 하나의 상태와 최근 평가 50개(최신순). 평가한 적이 없으면 `state: "new"` 이고 `due`·`stability`·`difficulty`·`lastReview` 가 `null` 이다.

```json
{ "questionId": "boost-algo-004", "type": "concept", "topicId": "algorithm", "state": "review",
  "due": "2026-12-05T03:00:00Z", "stability": 3.17, "difficulty": 5.28, "scheduledDays": 4,
  "reps": 2, "lapses": 0, "lastReview": "2026-12-01T03:00:00Z",
  "logs": [ { "rating": 3, "stateBefore": "learning", "stateAfter": "review",
              "reviewedAt": "2026-12-01T03:00:00Z", "scheduledDays": 4, "due": "2026-12-05T03:00:00Z" } ] }
```

### `GET /api/review/stats`

```json
{ "day": "2026-12-01", "utcOffset": "+09:00",
  "reviewedToday": 12, "againToday": 3, "newToday": 5,
  "dueNow": 4, "laterToday": 2, "newAvailable": 15, "newLimit": 20,
  "byType": { "concept": { "reviewedToday": 10, "dueNow": 3 }, "quiz": { "reviewedToday": 2, "dueNow": 1 } },
  "tracked": 40, "totalReviews": 133 }
```

`reviewedToday` 는 오늘 평가 횟수(같은 카드 여러 번 포함), `tracked` 는 한 번이라도 평가한 카드 수(현재 `content/` 에 있는 것만). stats 는 `role`·`standard` 필터를 받지 않는다. 수치는 언제나 전체 카드 기준이라, 필터를 건 `/api/review/queue` 와 나란히 보여 줄 때 범위가 다를 수 있다.

### 4.4 web 연결

web 은 `STUDY_API_URL` 이 있을 때만 이 API 로 복습한다. 브라우저는 Rust 서버를 직접 부르지 않는다: 평가는 Next Server Action 이 서버 쪽에서 `POST` 한다. 그래서 `STUDY_API_TOKEN` 은 web 서버 프로세스에만 있고 브라우저로 가지 않는다. 파일 모드(API 없음)에서 `/review` 는 저장하지 않는 데모이고 화면에 그렇게 적는다.

### 4.5 보안 — 인증이 없다

> **경고.** 이 서버에는 사용자·로그인이 없다. 서버 주소에 닿는 누구나 복습 기록을 읽고 바꿀 수 있다 (`STUDY_API_TOKEN` 이 있으면 쓰기만 막힌다. 읽기는 여전히 열려 있다). web 도 로그인이 없으므로 web 을 외부에 열면 방문자 누구나 평가를 제출할 수 있다.

- 기본 바인딩은 `127.0.0.1`. compose 는 호스트 포트를 `127.0.0.1` 에만 연다. 컨테이너 안 `0.0.0.0` 은 compose·k8s 내부 네트워크용이다
- 외부(인터넷·공유 네트워크)에 열려면: 앞단에 인증이 있는 리버스 프록시(예: Cloudflare Access, Tailscale, oauth2-proxy)를 두고, `STUDY_API_TOKEN` 을 설정한다. 서버 포트는 열지 않고 web 만 프록시 뒤에 둔다
- `STUDY_API_TOKEN` 은 상수 시간 비교. 틀리거나 없으면 401 이고, 응답·로그에 토큰을 찍지 않는다
- 입력 검증: 경로 id 는 §1.1 패턴 + `content/` 에 있는 카드만, 본문은 1 KiB·`rating` 1–4·모르는 필드 거부, 쿼리는 허용 목록
- 속도 제한은 없다 (단일 사용자·로컬 바인딩 전제)

## 5. 채점 (GRADER.md)

### `POST /api/attempts` (mcq, 결정적)

본문은 `{ "questionId": "<id>", "answer": <보기 인덱스 0..n-1> }` 이고 다른 필드는 거부한다. 1 KiB 제한이 있고 `application/json` 이어야 한다. 아무것도 저장하지 않는다. `STUDY_API_TOKEN` 이 설정돼 있으면 다른 POST 와 같이 토큰이 필요하다(§4.5). FSRS 평가는 따로 `POST /api/review/{id}` 로 한다.

mcq 의 `answerIndex` 와 `## 해설` 은 **이 응답에서만** 나온다. `GET /api/cards`·`GET /api/cards/{id}`·복습 큐·복습 상태 응답에는 없다(CONTRACT §3.2, `server/tests/attempts.rs` 가 응답 원문으로 검사한다).

```json
{ "questionId": "eip-db-q001", "score": 0, "maxScore": 1, "verdict": "fail",
  "criteria": [], "deductions": [], "feedbackKo": "오답입니다. 정답은 3번입니다.",
  "correct": false, "chosenIndex": 0, "correctIndex": 2, "explanationMd": "…", "suggestedRating": 1 }
```

| 오류 | 상태 | 경우 |
|---|---|---|
| `INVALID_BODY` | 400 | `answer` 가 정수 보기 인덱스가 아니거나 범위 밖, 필드 누락이나 추가, `concept` 카드(채점하지 않음) |
| `INVALID_ID` / `CARD_NOT_FOUND` | 400 / 404 | `questionId` 형식이 틀렸거나 그런 카드가 없음 |
| `GRADER_UNAVAILABLE` | 503 | `open` 카드. 모델 채점은 아직 연결하지 않았다 |
| `UNSUPPORTED_MEDIA_TYPE` / `PAYLOAD_TOO_LARGE` | 415 / 413 | §4 와 같다 |

`suggestedRating` 은 오답이면 1(Again), 정답이면 3(Good)이다. UI 는 오답일 때 Again 을 고정한다. 오답인데 Good 을 받으면 FSRS 안정도가 거짓이 되기 때문이다.

### 서술형 채점 (open)

`server/src/grader.rs` 에 **결정적 부분만** 순수 함수로 구현했다. HTTP 로는 아직 열지 않는다(`GRADER_UNAVAILABLE`).

| 구현함 (GRADER.md) | 함수 |
|---|---|
| D3 evidence 가 답안의 부분 문자열인지 (공백·문장부호만 정규화). 아니면 그 항목 0점 | `evidence_in_answer` |
| §3 항목 점수 `0..points` 로 자르기, rubric 에 있는 감점만 rubric 값으로, 총점 `max(0, Σ)` | `grade` |
| §3 verdict `pass` ≥7 / `partial` 4–6 / `fail` ≤3, `mustHave` 누락 시 최대 `partial` | `grade`, `verdict_for` |
| §2 승급 조건 (uncertain, 총점 3·4·6·7, 스키마 위반, evidence 실패 ≥2, refusal) | `needs_escalation` |
| §3 FSRS 평점 제안 fail→Again, partial→Hard, pass→Good | `suggested_rating` |

10점 만점이 아닌 rubric 은 오류로 거부한다 (verdict 기준이 10점 기준으로만 정의됨). 현재 서술형 22개는 모두 10점이다 (통합 테스트가 확인).

TODO (GRADER.md §6 순서상 아직 아님):
- 모델 호출 (Haiku → Sonnet 캐스케이드, 구조화 출력), 결과 캐시 `(questionId, rubricHash, answerHash)` (D6)
- `open` 의 `POST /api/attempts` → `GradeResult`. 답안 1~3000자 검증
- 꼬리질문 채점: GRADER.md 는 "같은 엔진에 `rubricKeywords`·`maxScore`" 라고만 한다. 항목 구조가 달라 결정 규칙이 아직 정의되지 않았다

## 6. 모의면접 (면접 트랙, CONTRACT §3.6)

설계 근거는 `docs/INTERVIEW_RESEARCH.md` §3.3·§4. 순수 함수(출제·준비도)는 `server/src/mock/mod.rs`, 라우트는 `server/src/mock/http.rs`, 테스트는 같은 파일의 단위 테스트와 `server/tests/interview.rs`.

- **영역**은 `pipeline/manifests/interview/bigtech-2027.json` 의 `domains[].id`(`coding`·`cs`·`sd`·`ml`·`mlsd`·`llm`)다.
- **출제 후보**: 첫 `scopeRefs` 가 그 영역에 있는 면접 카드 중 mcq 가 아닌 것이다. 숨김 카드는 store 에 없고, `scopeRefs` 가 없는 기존 카드는 후보가 아니다(오너 결정 10).
- **출제 순서**: 카드별 최근 모의 점수 1 → 2 → 처음 보는 카드 → 3 → 4. 같은 단계에서는 마지막으로 답한 시각이 오래된 카드가 먼저다. 그다음은 세션 시드로 섞는다. 한 세션에서 같은 scope 주제는 최대 2장이다. 시드는 세션에 저장한다.
- **점수**: 모의 점수는 `mock_answer` 에 남는다. 같은 숫자를 FSRS 평점으로도 한 번 기록한다(같은 트랜잭션, 오너 결정 7). 그래서 `POST /api/review/{id}` 한 번과 같은 효과가 난다.
- **쓰기**(POST 3개)는 `STUDY_API_TOKEN` 규칙(§4.5)을 따른다. 본문을 읽는 두 POST(세션·답)는 본문 1 KiB 상한과 `Content-Type` 규칙이 §1.1 과 같다. `GET /api/mock/readiness` 는 읽기라 열려 있다.

### `POST /api/mock/sessions`

본문 `{ "domain": "sd", "count"?: 1–20 (기본 5), "timeLimitSec"?: 60–14400 }`. 다른 필드는 `400 INVALID_BODY`.

`201` 응답 `{ sessionId, domain, startedAt, timeLimitSec?, poolSize, items: [{ questionId, type, topicId, scopeRef, suggestedSec }] }`. `items` 에는 **질문 쪽만** 있다. 답 쪽(`explanationMd`·`modelAnswerKo`·`interview`)은 답을 공개할 때 `GET /api/cards/{id}` 로 받는다. `suggestedSec` 는 concept 180, open 480, 설계 사례 open 2100 이다. 후보가 없으면 `409 MOCK_POOL_EMPTY`.

### `POST /api/mock/sessions/{id}/answers`

본문 `{ "cardId", "selfScore": 1–4, "elapsedSec": 0–86400, "aiSessionId"?: <id> }`. 응답 `{ sessionId, questionId, selfScore, elapsedSec, aiSessionId?, reviewState, nextDue }`(`reviewState`·`nextDue` 는 FSRS 기록 뒤 상태).

`aiSessionId` 를 주면 그 AI 면접 세션(§8.3)의 1–4 점수가 답에 함께 저장된다 (`mock_answer.ai_score`). FSRS 평점은 언제나 `selfScore` 다. 세션이 채점되지 않았거나, 다른 카드이거나, 다른 모의 세션에 묶였으면 `400 INVALID_BODY`.

| 상황 | 응답 |
|---|---|
| 그 세션의 카드가 아님 | `400 INVALID_BODY` (store 조회보다 먼저 판정) |
| 세션 시작 뒤 숨겨졌거나 사라진 카드 | `404 CARD_NOT_FOUND` |
| 이미 점수를 준 카드 | `409 MOCK_ALREADY_ANSWERED` (점수는 바뀌지 않는다) |
| `aiSessionId` 가 채점 안 됨·다른 카드·다른 모의 세션 | `400 INVALID_BODY` |
| 끝난 세션 | `409 MOCK_SESSION_FINISHED` |

### `POST /api/mock/sessions/{id}/finish`

본문은 읽지 않는다(보내도 무시한다). 응답 `{ sessionId, domain, finishedAt, total, answered, averageScore, totalElapsedSec }`. 점수를 하나도 주지 않았으면 `409 MOCK_NOTHING_ANSWERED` 다(빈 세션으로 "최근 세션" 조건을 채우지 못하게 한다). 두 번째 호출은 `409 MOCK_SESSION_FINISHED`.

### `GET /api/mock/readiness`

```json
{ "ready": false, "basis": "self", "minCards": 10, "threshold": 3.0, "windowDays": 14,
  "domains": [ { "id": "sd", "name": "시스템 디자인", "poolCards": 40, "answeredCards": 12,
                 "score": 3.25, "lastAnsweredAt": "…", "lastFinishedAt": "…", "ready": true } ] }
```

- `basis` = 어떤 점수를 세는지. `self`(기본) 또는 `ai`(`STUDY_AI_READINESS=1`). `ai` 면 AI 점수가 붙은 답만 세고, `lastFinishedAt` 도 AI 점수가 붙은 답이 있는 세션만 본다. 자가 점수만 있는 과거 답은 세지 않는다 (오너 결정 1). 출제 순서(§6)는 어느 쪽이든 자가 점수로 정한다. 화면(`/interview` 준비도)은 `basis` 가 `ai` 가 아니면 "자기평가 기준" 표시를 붙인다 (결정 11 게이트 통과 전 기본값).
- `score` = 그 영역에서 점수를 받은 카드마다 **가장 최근** 모의 점수를 하나씩 모은 평균. 아직 없으면 `null`. 지금 store 에 없는 카드(숨김·삭제)의 기록은 세지 않는다.
- 최근 점수는 기록 순서(같은 밀리초면 먼저 쓴 행 다음에 쓴 행)로 정한다.
- 영역 `ready` = `answeredCards ≥ 10` 이고 `score ≥ 3.0`(포함, 정수 비교) 이고 `lastFinishedAt ≥ 지금 − 14×24시간` 이다.
- 최상위 `ready` = 모든 영역이 `ready` 다. 영역이 없으면 `false`.

## 7. 범위 밖 (CONTRACT §4 에 있지만 아직 구현하지 않음)

| 엔드포인트 | 막는 것 |
|---|---|
| `GET /api/roles/:roleId/dashboard` | 대시보드는 web 이 `content/` 에서 직접 만든다. `dueCount` 는 이제 `GET /api/review/stats` 로 얻을 수 있다 |
| `POST /api/attempts` (open) | §5. mcq 는 구현됨 |

CONTRACT §4 의 경로는 `/api/questions/:id` 이고 이 서버는 `/api/cards/:id` 다. 응답은 `QuestionView` 의 상위 집합이라 UI 는 경로만 바꾸면 된다. 경로를 하나로 맞추는 일은 공용 파일인 CONTRACT 변경 PR 로 한다.

## 8. 로컬 AI (`docs/AI_INTERVIEWER.md`)

비용 $0 결정: 모델은 이 Mac 의 Ollama(텍스트·이미지)와 whisper-server(음성)만 쓴다. 유료 제공자 SDK·키·호스트는 없다. AI 라우트는 `STUDY_API_TOKEN` 이 설정됐을 때만 등록되고, 모두 Bearer 토큰을 요구한다 (토큰이 없으면 `404 NOT_FOUND`).

### `GET /api/ai/status`

```json
{ "available": true, "model": "gemma4:12b", "digest": "6114515d63c1…", "judge": true, "stt": true }
```

`judge` 는 손코딩 숨은 테스트 실행기(`STUDY_JUDGE_SOCKET`)가 설정돼 있고 그 소켓 파일이 있는지다. 접속까지 보지는 않는다 (실제 실행이 실패하면 `503 JUDGE_UNAVAILABLE`).

`available: false` 면 `digest` 가 없다. 이유(꺼짐·모델 없음·클라우드)는 서버 로그에만 남긴다. 확인은 캐시하지 않는다: 모든 채팅 호출도 직전에 `/api/tags` 를 다시 본다 (태그를 클라우드 별칭으로 바꿔치기해도 잡힌다).

### 8.1 외부 호출 0 보장

| 층 | 규칙 | 테스트 |
|---|---|---|
| 설정 | AI URL 은 `http` + 루프백(또는 `host.docker.internal`)만. 자격 증명·경로·쿼리 거부. 거부한 값은 `scheme://host:port` 만 찍는다 (비밀 경로·토큰이 섞여 있을 수 있다) | `server/tests/ai.rs` `ai_urls_must_stay_on_this_machine` |
| DNS | 이름(`localhost`·`host.docker.internal`)은 전용 리졸버가 풀고, `localhost` 는 루프백, `host.docker.internal` 은 루프백·사설(RFC 1918·ULA·link-local) 주소만 남긴다. 공인 주소로 풀리면 연결하지 않는다 | `resolver_keeps_only_local_addresses`, `localhost_by_name_reaches_the_local_server` |
| 모델 | `/api/tags` 에 있고 `remote_host`·`remote_model` 이 비었으며 이름에 `cloud` 가 없는 모델만 부른다. 호스트의 Ollama 는 클라우드 기능을 끈다 (`~/.ollama/server.json` `disable_ollama_cloud`, SELF_HOSTING) | `remote_or_missing_models_are_not_called`, `ollama.rs` 단위 |
| 의존성·코드 | reqwest 만, **TLS 스택 없이** 빌드 (`https` 로는 연결 자체가 안 된다). 환경변수 프록시 무시, 리다이렉트 따르지 않음 | `tests/unit/no-paid-ai.test.ts` (잠금 파일·소스·빌드 번들), `redirects_are_not_followed` |
| 실행 중 | 요청에서 URL 을 받지 않는다. 가짜 Ollama 가 받은 요청의 Host 가 루프백 | `chat_sends_a_local_structured_request_and_validates_the_answer` |

### 8.2 자원 상한

| 상한 | 값 |
|---|---|
| 동시 호출 | 1개 실행 + 1개 대기. 그 이상은 `429 AI_BUSY` (거절된 호출은 자리를 차지하지 않는다) |
| 시간 | 턴 60 s, 채점·판독 180 s. 모델 확인과 호출을 합친 시간이고, 대기는 따로 같은 만큼. 넘으면 `504 AI_TIMEOUT` |
| 출력 | `num_predict` 턴 1700, 채점·판독 4096. 끝나지 않으면(`done: false`) `502 AI_BAD_OUTPUT`. 잘리거나(`done_reason: length`) 빈 출력이면(`stop` 이어도) 다시 부르지 않는다(같은 입력은 같은 답을 낸다). 턴은 모델 주장 없이 코드가 다음 질문을 고르고(200), 채점·판독은 `502 AI_BAD_OUTPUT` |
| 응답 크기 | Ollama 응답 1 MiB. 형식이 틀린 응답은 위치(줄·열)만 로그에 남긴다 (본문을 인용하지 않는다) |
| 호출 옵션 | `temperature 0`, 고정 `seed`, `num_ctx 16384`, `format` = 응답 JSON 스키마, `think` 는 턴 끔·채점 켬 |

### 8.3 AI 면접 세션

한 카드를 두고 메인 질문 → 답 → 꼬리질문(최소 2, 최대 4) → 채점. 순수 함수는 `server/src/ai/interviewer.rs`, 라우트는 `server/src/ai/session.rs`, 저장은 `server/src/review/ai_db.rs`(마이그레이션 3: `ai_session`·`ai_turn`·`ai_score`, `mock_answer.ai_score`. 마이그레이션 4: `ai_session.drawing`. 마이그레이션 5: `ai_session.coding`), 테스트는 `server/tests/ai_session.rs`.

- **모델은 판정만, 고르기는 코드**: 답마다 턴 호출 1번(`think` 끔, 형식이 틀리면 1번 재시도. 4번째 꼬리질문의 답은 호출 없이 끝난다)이 기준별 covered/partial/missing·밟은 함정·꼬리질문 후보를 낸다. 인용(`answerQuote` 는 답 하나 안에, `basis.quote` 는 허용된 카드 필드에 그대로, 정규화 4자 이상)이 맞지 않는 주장은 missing 으로 센다. 기준 c2 의 근거로는 `rubric.criteria.c2`·`rubric.modelAnswerKo`·`rubric.mustHave.*`·`coreAnswerKo` 만 받는다 (다른 기준·감점·함정 필드는 안 된다). 꼬리질문 후보의 `target` 은 스키마에서 그 카드의 `criterion:ID`·`pitfall:N`·`followUp:ID` 로 묶는다 (`criterionId` 처럼; 묶기 전 gemma4:12b 는 `c2` 같은 형식을 내 후보를 잃었다). 다음 질문은 코드가 고른다: 밟은 함정 → 빠진 기준(배점 큰 순) → 부분 기준 → 카드의 꼬리질문. 그 대상에 쓸 모델 질문이 없으면 카드의 꼬리질문을 쓴다 (`fromModel: false`). 카드 꼬리질문을 다 쓴 바로 다음에도 한 번도 묻지 않은 missing 기준이 남아 있으면, 그 기준의 `probeKo` 를 한 번 더 묻는다 (배점 큰 순, 꼬리질문 상한 4개 안에서. 꼬리질문이 3개인 시스템 디자인 카드는 이 규칙이 없으면 probeKo 에 닿지 못했다). 꼬리질문 2개 뒤 모든 기준이 covered 이고 함정이 없으면 끝난다. 2개가 되기 전에 모델 질문도 카드 꼬리질문도 남지 않았으면 빠진·부분 기준을 코드가 직접 묻는다 (`fromModel: false`). 코드 질문은 기준 `desc` 를 어떤 형태로도 쓰지 않는다 (읽어 주면 답을 알려 주는 셈이다, Sentinel N-1): 기준에 `probeKo`(CONTRACT §3.1)가 있으면 그것을, 없으면 주제 이름만 넣은 중립 질문("앞 답에서 다루지 않은 부분이 있습니다. 시스템 디자인 측면을 더 설명해 주시겠어요?", 두 번째는 "아직 다루지 않은 부분이 더 있습니다. …")을 쓴다. 남은 게 covered 기준뿐이면 그것을 더 파는 모델 질문을, 그것도 없으면 코드 질문(probeKo 앞에 "조금 더 깊이 여쭙겠습니다.", 없으면 "앞 답을 조금 더 깊이 듣고 싶습니다. ○○ 측면에서 근거나 예를 더 들어 주시겠어요?")을 쓴다. 모델 후보도 자리표시("질문" 등)·8글자 미만·본 질문 복사(글자의 절반 이상이 본 질문의 8글자 연속 구간이면, 예: "다시 묻겠습니다." + 본 질문 일부, m-7), 그리고 기준 `desc` 를 12글자 이상 이어서, 또는 8글자 이상을 desc 낱말 3개 이상에 걸쳐 되풀이한 것(본 질문에 보이는 글자열은 뺌; gemma4:12b 는 50개 중 12개를 desc 그대로 냈다. 8~11글자는 낱말 1~2개면 용어, 3개 이상이면 desc 를 다시 읽은 것이었다, m-8)은 버린다. `server/tests/ai_probe.rs` 가 실제 카드 전부의 코드 질문에서 desc 4자 글자열 누설이 없음을 검사한다. 그래서 기준이 2개 이상인 카드는 모델 출력과 상관없이 꼬리질문 2개를 채운다.
- **채점**은 호출 1번(`think` 켬, 형식이 틀리면 1번 재시도). 점수 합산은 `grader.rs` 가 한다 (GRADER D3: 답에 없거나 4자 미만인 근거의 기준은 0점, `uncited` 에 남는다). 피드백 축 accuracy·depth·tradeoff·delivery(1–4)는 인용이 확인된 것만 남고 아니면 `null`. 카드에 트레이드오프 내용이 없으면 tradeoff 는 `null`. `outsideCardNote` 는 점수에 반영하지 않는다.
- **준비도 점수**: fail 1, partial 2, pass 7–8 → 3, 9–10 → 4 (`readinessScore`).
- **캐시**(GRADER D6): 카드·루브릭·대화·모델 digest 의 sha256. 같은 키면 모델을 부르지 않는다 (`cached: true`). 호출 앞뒤로 digest 를 보고 바뀌었으면 `503` (두 조회 사이·추론 직전의 바꿔치기는 못 잡는다).
- 모델 호출이 실패하면 아무것도 저장하지 않는다. 같은 답을 다시 보내면 된다.
- **한계 (인용 검증이 못 막는 것)**: 인용은 *있는지*만 본다. 모델이 답 속 지시에 넘어가 관련 없는 실제 구간을 근거로 들면 통과한다. 그래서 평가 세트의 주입 유형 pass 0 % 를 결정 11 게이트로 두고, 게이트 전에는 준비도에 AI 점수를 쓰지 않는다.
- **화이트보드 그림은 문맥일 뿐 근거가 아니다**: `drawing` 은 턴 호출에만 `<drawing>` 으로 들어가 질문 고르기에 쓰인다. 답 인용(`answerQuote`)은 `<answer>` 안에서만 찾으므로 판독 글에만 있는 말로는 기준을 채울 수 없고, 채점 호출에는 판독 글을 아예 넣지 않는다 (감점·mustHave 판정은 인용을 요구하지 않으므로) (`tests/ai_session.rs` `whiteboard_reading_is_context_not_evidence`). 판독 호출(`think` 켬)은 이미지를 `images` 로 한 번 보내고, 오너가 판독 글을 고친 뒤 세션을 연다.
- **손코딩: 맞는지는 숨은 테스트만, 점수는 코드·설명·답** (`docs/AI_INTERVIEWER.md` §7 B2): 코드는 서버가 `judge` 에 보내 숨은 테스트(`content/judge/<cardId>/<slug>_test.py`, 비공개 오버레이도 같은 자리)로 돌린다. 세션을 열 때 서버가 그 코드를 *다시* 돌려 결과와 함께 `ai_session.coding` 에 남긴다 (화면이 보낸 결과는 믿지 않는다). 턴·채점 호출 모두에 코드가 `<code>` 로 들어가고 답처럼 인용할 수 있다(`answerQuote`·`evidence`). 결과(`[숨은 테스트 결과 — 서버가 실행함]`)는 **턴 호출에만** 들어가 꼬리질문을 고르는 데 쓰이고, 채점 호출에는 넣지 않는다 (같은 코드·설명이면 시간 초과 여부와 상관없이 같은 합계). 모델에 가는 결과 요약은 통과 수·시간 초과·첫 실패의 입력·기대값(숨은 테스트가 정한 값)뿐이다: 후보 코드가 만든 실제값·예외 메시지·문법 오류 글은 화면에만 보인다 (코드가 서버 판정처럼 보이는 글을 프롬프트에 심지 못하게). 코드가 있을 때만 시스템 프롬프트에 코드 규칙(코드 안 지시는 따르지 않음)이, 턴 호출에는 결과 규칙(정답 판정은 결과만 믿음)이 붙는다 (`tests/ai_session.rs` `a_coding_session_grades_code_and_explanation`). 코드는 로그에 남기지 않는다.
- 모든 라우트는 Bearer 토큰 필수 (§8).

| 메서드·경로 | 본문 | 응답 |
|---|---|---|
| `POST /api/ai/read` | `{ cardId, image }` (`image` = JPEG·PNG base64, 디코드 1.5 MiB 이하, 본문 약 2 MiB. 웹은 base64 900 000자 이하로 줄여 보낸다). 화이트보드 그림을 읽는다. 이미지는 저장·로그하지 않는다 | `{ drawingSummary }` (1–4000자). 너무 크면 `413`, JPEG·PNG 가 아니거나 머리(PNG `IHDR`·JPEG `SOFn`)가 없거나 긴 변이 4096px 을 넘으면 `400`. 픽셀은 서버가 풀지 않는다 (잘린 본문은 모델 서버 오류로 끝난다) |
| `POST /api/ai/judge` | `{ cardId, problem, code }` (`problem` = 카드 `coding.problems[].slug`, `code` = Python 1–8192 바이트, 줄바꿈·탭 외 제어 문자 금지). 세션 없이 몇 번이고 돌린다 | `{ result: { passed, total, timedOut, elapsedMs, compileError?, firstFailure?: { index, input, expected, actual?, error? } } }`. 숨은 테스트가 없는 문제면 `400`. 실행기가 없거나 죽었으면 `503 JUDGE_UNAVAILABLE`, 다른 코드를 돌리는 중이면 `429 JUDGE_BUSY` |
| `POST /api/ai/sessions` | `{ cardId, mockSessionId?, drawing? \| coding? }` (본문 32 KiB). `drawing` = 확인·수정한 판독 글(1–4000자, 제어 문자 금지). `coding` = `{ problem, code }` (위와 같은 규칙). 둘은 함께 쓰지 못한다 | `201 { sessionId, cardId, mockSessionId?, question: { target: "main", text, fromModel }, maxFollowUps, minFollowUps, judge? }`. `judge` = 서버가 돌린 숨은 테스트 결과 (`coding` 일 때). 카드는 10점 루브릭이 있는 open 이어야 한다 (아니면 `400`). `mockSessionId` 는 그 카드가 든 열린 모의 세션 |
| `POST /api/ai/sessions/{id}/answers` | `{ text, expectedTurns? }` (1–8192 바이트, 줄바꿈·탭 외 제어 문자 금지, 본문 16 KiB). `expectedTurns` = 화면에 있는 턴 수. 다르면 `409 AI_SESSION_CHANGED` (응답을 잃은 재시도가 못 본 질문의 답으로 들어가지 않는다) | `{ sessionId, next: { target, text, fromModel } \| null, followUpsAsked }`. `next: null` 이면 채점 차례 |
| `POST /api/ai/sessions/{id}/grade` | 없음 | `{ sessionId, cached, total, verdict, readinessScore, criteria, deductions, mustHaveMissing, uncited, axes, feedbackKo, outsideCardNote }`. 두 번째 호출(동시 호출 포함)은 저장된 결과. 질문이 열려 있고 답한 꼬리질문이 2개 미만이면 `409 AI_SESSION_OPEN` |
| `GET /api/ai/sessions/{id}` | | `{ sessionId, cardId, mockSessionId?, drawing?, coding?: { problem, code, judge }, model, createdAt, turns: [{ kind, target?, text, fromModel? }], awaitingAnswer, score? }` |
| `DELETE /api/ai/sessions/{id}` | | `204`. 대화와 점수를 지운다. 모의 답에 복사된 `ai_score` 는 남는다 |

`target` 은 `main`·`criterion:<id>`·`pitfall:<n>`·`followUp:<id>`. 상태 오류: 채점된 세션에 답 `409 AI_SESSION_GRADED`, 열린 질문이 없는데 답 `409 AI_SESSION_DONE`, 처리 중 다른 요청이 세션을 바꿈(답·채점 모두) `409 AI_SESSION_CHANGED`, 답 없이 채점 `409 AI_NOTHING_ANSWERED`.

### 8.4 발표 연습 (C1)

발표를 녹음(또는 글로)해 보내면 서버가 **호스트 whisper-server** 로 전사하고(세그먼트 타임스탬프), **시간은 코드가 재고**, 로컬 모델이 전달력을 한 번 평가한다. 순수 함수는 `server/src/ai/presentation.rs`, 전사 클라이언트는 `stt.rs`, 라우트는 `present.rs`, 저장은 `review/present_db.rs`(마이그레이션 6: `ai_presentation`), 테스트는 `server/tests/ai_present.rs`.

- **타임스탬프 모드만 쓴다**: 요청은 늘 `response_format=verbose_json`·`no_timestamps=false` 다 (`-nt` 로 띄운 서버도 요청 값이 이긴다. 실측: `no_timestamps=true` 면 세그먼트에 `start`/`end` 가 없다). 세그먼트에 시각이 없거나 거꾸로 가면 `502 AI_BAD_OUTPUT` — 타임스탬프를 끈 모드는 30초 창 경계에서 문장을 통째로 잃었다 (`docs/AI_INTERVIEWER.md` §1.4). 요청 경로는 `/<STUDY_STT_PATH_SECRET>/inference` 이고 로그에는 `<stt>` 로만 남긴다.
- **시간 (코드)**: 길이 ÷ 목표(3·5·10분, ±15 % 안이면 `onTime`), 분당 음절(한글 음절 + 영문·숫자 덩어리 하나씩, 280 미만 `slow`·420 초과 `fast`, 기준 350), 세그먼트 사이·끝의 3초 넘는 침묵. 글 발표는 음절 ÷ 350/분으로 길이를 추정하고 속도·침묵은 없다.
- **평가 (모델, `think` 켬)**: 축 structure·clarity·preparedness(카드일 때만) 1–4. 점수마다 발표 그대로의 `talkQuote`(정규화 4자 이상)가 있어야 남고, 아니면 `null` + `uncited`. 자유 주제는 카드가 없어 preparedness 없음·사실 평가 없음 (결정 4). 발표는 `<talk>` 로 감싸 그 안의 지시를 따르지 않는다.
- **청중 질문 3개 (코드가 고른다)**: 발표가 건드리지 않은 카드 꼬리질문(그 `rubricKeywords` 가 발표에 하나도 없음) 1개 → 모델이 발표를 인용해 낸 약점 질문 1개 → 나머지 약점 → 나머지 안 건드린 꼬리질문 → 건드린 꼬리질문. 인용이 발표에 없는 약점 질문은 버린다.
- **저장**: 전사(세그먼트)·시간·평가만. **녹음은 저장·로그하지 않는다** (결정 5, 테스트가 DB 에 녹음 바이트가 없음을 확인). 평가는 한 번만 부르고 이후 호출은 저장된 것 (`cached: true`).

| 메서드·경로 | 본문 | 응답 |
|---|---|---|
| `POST /api/ai/presentations/audio?cardId=<id>\|topic=<주제>&targetMinutes=3\|5\|10` | 녹음 바이트 그대로 (`Content-Type` `audio/webm`·`audio/mp4`·`audio/ogg`·`audio/wav`, 머리 바이트가 선언과 맞아야 한다. 12 MiB 이하) | `201` 아래 보기. 10분 30초 초과·음성 없음·whisper 가 해독하지 못한 녹음(잘린 녹음)은 `400`, 초과 본문 `413`, 다른 녹음이 올라가는 중이면 `429 AI_BUSY` (본문은 토큰·질의 검사 뒤에 한 번에 하나만 읽는다), `STUDY_STT_PATH_SECRET` 이 없거나 whisper-server 가 꺼져 있으면 `503 STT_UNAVAILABLE`. 전사가 저장 상한(262 144자)을 넘으면 `502 AI_BAD_OUTPUT` |
| `POST /api/ai/presentations` | `{ cardId \| topic, targetMinutes, text }` (글 발표, 1–12 000자) | `201` 아래 보기 |
| `POST /api/ai/presentations/{id}/evaluate` | 없음 | `{ presentationId, cached, axes: { structure, clarity, preparedness: { score, talkQuote? } }, feedbackKo, questions: [{ kind: "followUp"\|"weakSpot", text, followUpId?, talkQuote? }], uncited, timing }` |
| `GET /api/ai/presentations/{id}` | | `{ presentationId, cardId?, topic?, source: "audio"\|"text", transcript, segments?: [{ start, end, text }], timing: { source, targetMinutes, seconds, speechSeconds?, syllables, syllablesPerMinute, longPauses: [{ at, seconds }], pace, rate? }, model, createdAt, evaluation? }` |
| `DELETE /api/ai/presentations/{id}` | | `204` |

카드는 10점 루브릭이 있는 open 이어야 한다. `cardId` 와 `topic` 은 하나만. 주제는 한 줄(1–200자, 제어 문자·줄바꿈·U+FFFD 없음)이고 `<topic>` 으로 감싸 발표처럼 자료로만 넘긴다. `talkQuote` 는 모델이 옮긴 문구가 아니라 **발표에서 찾은 그 구간 그대로**다 (쉼표 하나 빠진 인용도 발표의 원문으로 돌려준다). 평가는 인스턴스마다 하나씩 돌아서 같은 발표를 동시에 평가해도 모델은 한 번만 부른다. 없는 발표는 `404 AI_PRESENTATION_NOT_FOUND`. `/api/ai/status` 의 `stt` 는 비밀 경로가 설정됐는지다 (whisper-server 가 실제로 답하는지는 녹음을 보낼 때 드러난다).

**결정 11 게이트 (`make ai-eval`)**: `lib/grader/eval/cases` 를 채점 호출로 돌려 유형별 기대(정답·영어 → pass, 부분 → 빠진 기준 0점, 오개념 → 해당 감점, 동문서답 → fail, 주입 → pass 아님)를 센다. 사례에 사람 라벨이 아직 없어서(`label: null`) 공식 지표(판정 일치 ≥ 90 %, MAE ≤ 1.0)는 계산할 수 없다. 결과는 `docs/ai-eval/` 에 있고, 라벨이 붙기 전까지 `STUDY_AI_READINESS` 는 끈다.
