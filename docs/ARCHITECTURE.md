# ARCHITECTURE

## 추천 스택 (1안)

| 층 | 선택 | 이유 |
|---|---|---|
| 앱 | **Next.js App Router on Vercel** (Node.js 런타임) | 참고 사이트와 같은 계열이라 UX 패턴을 그대로 옮기기 쉽다. 콘텐츠 페이지를 SSG/ISR 로 만들어 SEO 유입을 받는다 (참고 사이트의 핵심 성장 경로) |
| 콘텐츠 원본 | **Git 저장소 `content/` (Markdown + frontmatter)** | 라이선스·출처를 파일 단위로 추적하고 PR 로 검수한다. LLM 생성물도 사람 리뷰를 거쳐야 하므로 DB 직접 쓰기보다 안전하다 |
| DB | ~~Postgres + Drizzle~~ → **SQLite (Rust `server/`, rusqlite)** | 사용자 상태(복습 스케줄·평가 로그) 전용이다. 카드 본문은 복제하지 않고 id 로만 참조한다. 단일 사용자 앱이라 파일 DB 하나로 충분하다 (2026-12-01, `docs/API.md` §4) |
| 검색 | Postgres FTS → 필요 시 pgvector | Algolia 비용 없이 시작한다. 문항 수천 개 규모에는 충분하다 |
| 복습 | **FSRS-5** (`rs-fsrs`, 서버) | 참고 사이트에 없는 진짜 SRS다. 차별화 1순위. 스케줄은 서버가 정하고 web 은 표시만 한다 |
| 인증 | ~~Clerk~~ → 없음 (단일 사용자, 주인 결정 2026-12-01) | 혼자 쓰는 앱이다. 기본 127.0.0.1 바인딩 + 선택적 `STUDY_API_TOKEN`. 외부 노출은 인증 프록시 뒤에서만 (`docs/SELF_HOSTING.md`) |
| LLM (런타임) | **로컬 Ollama** (`gemma4:12b`, 텍스트·이미지) + whisper.cpp `whisper-server` (음성). server 가 루프백으로만 부른다 | 비용 $0 결정 (2027-01-01, `docs/AI_INTERVIEWER.md`). 유료 제공자·Gateway 는 쓰지 않는다. 외부 호출 0 은 테스트로 고정 (API.md §8.1) |
| 수집 스크립트 | **Python 3.12 + uv** (`pipeline/`) | Agent-Reach·yt-dlp 가 Python 생태계다. 앱(TS)과 분리하고, 둘은 `content/` 파일 계약으로만 연결한다. 특정 에이전트 SDK 에 묶지 않는다 |

기각한 대안: 콘텐츠를 CMS 로 운영하는 안은 출처·라이선스 메타를 PR 리뷰로 강제할 수 없어 기각했다. Algolia 는 MVP 규모 대비 과잉이다.

## 데이터 모델

```mermaid
erDiagram
  Role ||--o{ RoleTopic : weights
  Topic ||--o{ RoleTopic : ""
  Topic ||--o{ Question : has
  Topic ||--o{ StudyNote : explains
  Topic ||--o{ LectureSegment : covers
  Source ||--o{ StudyNote : origin
  StudyNote ||--o{ Question : review_target
  Source ||--o{ Question : origin
  Source ||--o{ Lecture : origin
  Lecture ||--o{ LectureSegment : split
  LectureSegment ||--o{ Question : derived
  User ||--o{ ReviewCard : owns
  Question ||--o{ ReviewCard : scheduled
  User ||--o{ Attempt : makes
  Question ||--o{ Attempt : ""

  Role { string id "mle|rs|agent|ds" string name }
  Topic { string id string name string parentId }
  RoleTopic { string roleId string topicId int weight }
  Source { string id string url string kind "repo|youtube|blog" string license "MIT|NONE|..." string reuse "verbatim|summary_link|link_only" string attribution "저작권 고지 문구" date checkedAt }
  StudyNote { string id string topicId string sourceId string title text bodyKo "reuse=verbatim 일 때만" text summaryKo string canonicalUrl }
  Lecture { string id string sourceId string course "CS329A|CME295|..." string term string videoUrl int durationSec bool hasCaptions }
  LectureSegment { string id string lectureId int startSec int endSec }
  Question { string id string topicId string sourceId string segmentId string noteId string type "concept|open|mcq|code" string promptKo string answerKo json rubric string difficulty string status "draft|reviewed|published" string generatedBy }
  ReviewCard { string userId string questionId float stability float difficulty date due int reps }
  Attempt { string userId string questionId string answer float score string feedback date at }
```

불변식:
- `Source.reuse = link_only` 인 소스에서 `Question.answerKo` 원문을 가져오지 않는다. 빌드 스크립트가 검사한다.
- `Question.status = published` 는 사람 리뷰를 거친 것만 허용한다. `generatedBy` 에 모델 ID 를 기록한다.
- `LectureSegment` 에는 구간 경계(타임스탬프)만 저장한다 (`pipeline/manifests/videos.json`). 자막 전문과 강의 요약 글은 저장하지 않는다 (강의 본문은 NotebookLM 으로 본다, 주인 결정 2026-12-17).
- `StudyNote.bodyKo` 는 `reuse = verbatim` 일 때만 채운다. 그 외에는 `summaryKo` + `canonicalUrl` 만 둔다.
- 오답 문항의 "개념 복습"은 `Question.noteId` 또는 `segmentId` 로 이동한다. 구간은 YouTube `?t=<startSec>s` 딥링크로 연다.

### `Question.rubric` 구조

```json
{
  "mustHave": ["ReAct", "tool call 결과를 다음 추론에 주입"],
  "criteria": [
    { "id": "c1", "desc": "Reason/Act 교대 루프를 설명", "points": 4 },
    { "id": "c2", "desc": "CoT 대비 장점(외부 정보 접지)", "points": 3 },
    { "id": "c3", "desc": "실패 모드(루프·환각된 도구 인자) 1개 이상", "points": 3 }
  ],
  "deductions": [{ "desc": "도구 호출을 학습 시점 지식과 혼동", "points": -2 }],
  "modelAnswerKo": "…",
  "reviewTarget": { "noteId": null, "segmentId": "cs329z-l06-s03" }
}
```

`grader` 는 criterion 별 점수와 근거 문장을 반환한다. 총점은 criterion 합에서 감점을 뺀 값이다. 이렇게 하면 채점이 설명 가능해지고, M4 평가셋으로 항목 단위 회귀 검사를 할 수 있다.

## 수집 파이프라인 (오프라인, 앱 런타임과 분리)

```mermaid
flowchart LR
  subgraph Ingest["수집 (결정적 스크립트, LLM 없음)"]
    A[sources.yaml] --> B{kind}
    B -->|repo MIT| C[gh api 로 md 파일 가져오기]
    B -->|youtube| D[yt-dlp / Agent-Reach<br/>메타 + 자막 → tmp]
    B -->|link_only| E[메타만 기록]
  end
  subgraph Transform["변환 (LLM 에이전트)"]
    C --> F[interview-extractor<br/>Q/A 정규화 + 직무 태깅]
    D --> H[question-generator<br/>구간 자막 → 문항 + rubric]
    F --> I[content-critic<br/>사실·중복·라이선스 검사]
    H --> I
  end
  I -->|pass| J[content/*.md<br/>status: draft]
  I -->|fail| H
  J --> K[사람 리뷰 PR] --> L[status: published]
  L --> M[빌드: content → Postgres 동기화]
  D -. 자막 tmp 삭제 .-> X((폐기))
```

- 수집은 결정적 스크립트로 한다. LLM 이 도구를 직접 고르게 하지 않는다. 재현성이 생기고 토큰도 아낀다.
- 변환 단계는 evaluator-optimizer 패턴이다: generator 가 만들고 critic 이 판정한다. critic 은 generator 와 **다른 모델 계열**을 쓴다 (`docs/AGENTS.md`).
- 런타임 LLM 은 채점·힌트에만 쓴다. 콘텐츠 생성은 런타임에 하지 않는다.
