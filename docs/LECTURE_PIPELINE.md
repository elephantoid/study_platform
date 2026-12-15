# 강의 근거 검증 파이프라인

강의 영상을 한국어 학습 글로 바꿀 때 **문장마다 자막 cue 를 인용하게 하고, 인용으로 뒷받침되는 문장만 남기는** 파이프라인이다. 정밀도는 초안 도구가 아니라 검증기에서 나온다. 설계 근거는 2026-12-01 조사 보고서(NotebookLM 초안 + 자막 근거 검증)다.

**지금 있는 것:**

- 근거 팩, claims 원장 스키마, 결정적 검사, 회귀 하네스(PR 1)
- 판정자 2명(PR 2)
- 초안기(API, NotebookLM 붙여 넣기), `lecture-run`, 사람 라벨 시트(PR 3)

모델 호출은 `lecture-draft`·`lecture-judge`·`lecture-run`·`lecture-regress --judge` 를 명시적으로 실행할 때만 일어난다. `content/lectures/` 는 읽기만 한다. 렌더는 PR 4 에서 한다.

## 주인 결정 (2026-12-01)

1. 초안은 자막만 넣는 API 초안이 기본이다. NotebookLM 출력 붙여 넣기는 선택 입력이다.
2. 다른 계열 판정자 2명이 모두 `supported` 일 때만 문장을 남긴다.
3. 강의 밖 보충 문장은 쓰지 않는다. 인용하지 못하는 문장은 버린다.
4. 모델 호출은 ai-harness 구독 CLI(`ai`)를 재사용한다. ai-harness 는 고치지 않고 CLI 만 부른다.
5. 첫 회 사람 라벨은 층화 표본 약 210건이다.
6. 생성 문장 필드(`summaryKo`, `slideUnits[*]` 텍스트)는 파이프라인이 렌더한다(PR 4). AG 는 구간 분할과 UI 메타만 맡는다.
7. ai-harness 쿼터에서 실패한 호출은 빠진다. 그래서 비용 상한은 강의당 **성공 호출 수** 예산으로 건다.

## 단계

```
RAW_DIR/yt/<lid>.json ──P1 lecture-pack──▶ work/<lid>/pack/evidence.{json,txt}      [결정적, PR 1]
                                             │  cue ID c0001… (transcriptSha256 에 고정)
초안기 (api | paste) ──P2 lecture-draft──▶ work/<lid>/draft/<sha12>.json           [모델 또는 사람, PR 3]
                                             │  ai review --model claude-sonnet-5-5 (anthropic) | NotebookLM 붙여 넣기 (google)
                                             │
                       P3 lecture-check ──▶ work/<lid>/checks/<sha12>.json          [결정적, PR 1]
                                             │  dropped / pending + 경보
                       P4 lecture-judge ──▶ work/<lid>/judged/<sha12>.json          [모델, PR 2]
                                             │  ai review(Gemini) + ai plan(Codex), 답은 judge-cache/
                                             │  kept / dropped / judge-failed
   lecture-run = P2 → P3 → P4 를 한 번에, 단계별 JSON 은 work/<lid>/run/<key>/       [PR 3]
   lecture-sample → work/labels/<name>/sheet.md·csv (사람 라벨, 결정 5)                 [PR 3]
                       P4b lecture-repair (J2) ─▶ 버린 문장을 근거만큼 줄여 다시 판정 → run/<key>/repaired.json  [PR 4]
                       P5 xreview       ──▶ 파일 단위 교차 검수                     [모델, 다음 PR]
                       P6 lecture-render ─▶ content/lectures/… (kept 만) + manifests/claims/<lid>.json  [PR 4]
```

`RAW_DIR` 는 `~/.cache/study-platform/raw` 이고 `STUDY_RAW_DIR` 로 바꿀 수 있다. `work/` 에는 자막 원문이 들어가므로 **어떤 경우에도 commit 하지 않는다** (CONTRACT §3.1, `summary_link`). 저장소에는 스키마, 코드, 직접 쓴 가짜 자막 fixture, 원문 인용이 없는 회귀 라벨만 둔다.

## 실행

```sh
cd pipeline
uv run ingest lecture-pack --only cme295-2025au-l01      # --only 없으면 RAW_DIR/yt 전부. 챕터도 수동 구간도 없는 강의는 skip
uv run ingest lecture-check --claims path/to/claims.json # 원장 검증 → 검사 → work/<lid>/checks/ 에 저장
uv run ingest lecture-regress --fetch                    # 실패본(ddf2e2e)을 git 에서 꺼내 RAW_DIR 에 두고 측정

# 모델 호출. 항상 --estimate 로 견적부터 본다. 견적이 --max-calls 를 넘으면 실행을 거부한다.
uv run ingest lecture-judge --claims path/to/claims.json --estimate
uv run ingest lecture-judge --claims path/to/claims.json --max-calls 6 [--segments <segmentId…>]
uv run ingest lecture-regress --judge --segments cme295-2025au-l01-s02 --estimate
uv run ingest lecture-regress --judge --segments cme295-2025au-l01-s02 --max-calls 2
```

같은 입력이면 같은 파일이 나온다. 시각이나 난수를 쓰지 않는다. 검사 결과 파일 이름은 입력 원장의 sha256 앞 12자다. `lecture-*` 는 `ingest all` 에 들어가지 않는다.

```sh
# 초안기와 한 번에 돌리기 (항상 --estimate 먼저)
uv run ingest lecture-run --only cme295-2025au-l01 --segments cme295-2025au-l01-s02 --estimate
uv run ingest lecture-run --only cme295-2025au-l01 --segments cme295-2025au-l01-s02 --max-calls 8
uv run ingest lecture-draft --only cme295-2025au-l01 --notebooklm-prompt   # NotebookLM 용 고정 프롬프트 파일
uv run ingest lecture-run --only cme295-2025au-l01 --from-paste answer.md --max-calls 30
uv run ingest lecture-sample --judged ~/.cache/study-platform/raw/work/<lid>/run/<key>/judged.json …
uv run ingest lecture-sample --labels ~/.cache/study-platform/raw/work/labels/<name>/sheet.md
```

## 근거 팩 (`study_pipeline/lecture/pack.py`)

- cue ID 는 cue 순번(`c%04d`, 1부터)이다. `transcriptSha256` 은 cue 목록 `(s, e, t)` 의 해시다. 자막을 다시 받아 해시가 바뀌면 그 원장의 모든 문장이 `transcript-changed` 로 떨어진다(D1).
- cue 는 시작 시각이 들어가는 챕터에 속한다. 챕터가 없는 강의는 `pipeline/overrides/segments.yaml` 의 수동 구간으로 팩을 만들고, 거기도 없으면 팩을 만들지 않는다(AG 가 구간을 먼저 나눠야 한다, CONTRACT §3.1). raw 자막 JSON 의 `segments` 가 비어 있어도 팩은 같은 파일에서 구간을 얻는다.
- `evidence.txt` 는 `[c0412 12:34.5] text` 형식이다. 초안기 입력(API 프롬프트, NotebookLM 텍스트 소스)으로 쓴다.
- `meta`(강의계획서·덱, ID `m01…`)는 자리만 있다. 아직 채우는 단계가 없어서 메타 문장은 모두 D8 에서 떨어진다.

## claims 원장 (`pipeline/schemas/lecture-claims.schema.json`)

- claim 하나는 한국어 문장 하나다. `cites` 는 cue 범위 `{from, to}` 또는 메타 출처 `{meta}` 다.
- `field` 는 렌더될 위치다. 형식은 `segments/<sNN>[/units/<uNN>]/<필드>[/<i>]`, `syllabus/<필드>`, `body/<i>` 다. 필드 이름은 `content/schema.json` 의 `segment`·`slideUnit`·`syllabus` 를 따른다.
- `kind` 는 `lecture | meta` 뿐이다. `supplement` 는 없다(결정 3).
- `status`:
  - `pending`: 결정적 검사를 통과하고 판정을 기다리는 상태.
  - `dropped`: `dropReasons` 가 필수다.
  - `kept`: 서로 다른 계열 판정 2개가 모두 `supported` 여야 한다(결정 2). 스키마는 2개 이상과 `supported` 를, `ledger.validate` 는 계열이 서로 다른지를 강제한다.
  - `judge-failed`: 판정을 끝내지 못한 상태다. 호출 실패(재시도 1회 후), JSON 이 아닌 응답, 응답에서 빠진 문장, 두 답이 같은 계열에서 온 경우가 여기에 든다. `judgeErrors` 가 필수다. 내용 판정이 아니므로 `unsupported` 로 취급하지 않고, 다음 실행에서 다시 묻는다. 렌더(PR 4)는 `kept` 만 쓰므로 이 상태의 문장은 화면에 나가지 않는다.
- `judges[]` 에는 계열·모델·backend·role·verdict·짧은 이유(한국어, 자막 인용 금지)·promptId·callId 를 남긴다. 원장에는 자막 원문을 넣지 않는다. 검사 결과의 `token` 도 문장 쪽 단어다.
- `content/schema.json` 과의 관계: 원장은 파이프라인 소유의 별도 파일이다. 강의 파일은 kept 문장을 렌더한 결과가 된다. 둘을 잇는 `generation.claimsRef` 는 계약 변경 사항이라 PR 4 에서 다룬다(아래 제안 목록).

## 결정적 검사 (`study_pipeline/lecture/checks.py`)

| ID | 검사 | 결과 |
|---|---|---|
| D1 | 해시 일치, lecture 문장은 cue 인용 1개 이상, 범위 3개 이하, 범위당 90초 이하, 존재하는 cue | drop (`no-citation` 등) |
| D2 | 인용이 문장의 구간 안(±30초) | drop |
| D3 | 범위가 앞으로 흐르고 겹치지 않음 / 같은 필드 안에서 문장 순서가 30초 넘게 거꾸로 가면 경보 / 카드 `timestampSec` 이 구간 안에 있고 단조 증가 | drop / 경보 |
| D4 | 영문 용어가 인용 cue ±60초에 있음. 대소문자·하이픈 무시, 복수형, 2~3단어 결합(SWE-bench), 약어 머리글자, 6자 이상은 편집 거리 1, 별칭(`pipeline/overrides/aliases.yaml`) | 경보 |
| D5 | 숫자(ISO 날짜, 1,600, 95%, "다섯 가지" 같은 한국어 수사)가 인용 cue ±60초에 있음. 영어 수사("one thousand six hundred", "fifty percent")도 셈. 단위는 값으로 비교한다: 문장의 "70억"은 7000000000 이고 자막의 "7 billion"과 맞는다. 맨 "70"은 "70억"의 근거가 되지 않는다 (2026-12-15) | 경보 |
| D6 | 슬라이드 번호는 PDF 덱이 있을 때만 쓸 수 있고 `deckPageCount` 이하여야 함. 홈페이지 URL 은 덱이 아니다. 파일 단위로는 기존 `check.slide_provenance` 를 재사용 | drop |
| D7 | 자막 12단어 연속 복사. `ingest check` 와 같은 함수(`check.find_copy`·`shingles_of`) | drop |
| D8 | 메타 문장은 팩의 `m*` 출처를 인용해야 하고 값(날짜·숫자·용어)이 그 출처에 있어야 함 | drop |
| D9 | 한 문장, 200자 이하, `;` 없음 | drop |
| D10 | 구간별 인용 cue 비율과 인용 없는 30초 블록(누락 탐지 입력) | 보고 |
| D11 | "보충(강의 밖)" 표기 문장 금지(결정 3) | drop |

D4·D5 는 drop 이 아니라 경보다. ASR 표기(Reflexion/reflection)와 의역 때문에 오탐이 있어서, 판정자에게 신호로 넘긴다. 별칭은 강의가 실제로 그 말을 했다는 근거가 있을 때만 추가한다.

## 초안기 (`study_pipeline/lecture/draft.py`, `paste.py`)

- **입력:** 한 챕터의 근거 팩 줄(`[c0412 12:34] text`)과 챕터 제목뿐이다. 다른 챕터나 메타는 넣지 않는다. 호출 1회 = 챕터 1개다.
- **프롬프트:** 고정 템플릿 `lecture-draft@1` 이다.
  - 자막이 말한 것만 쓴다. 일반 지식·교과서 정의·자막에 없는 예시·숫자·논문·이름과 "보충" 은 쓰지 않는다. 인용할 수 없으면 쓰지 않는다(결정 3).
  - 문장마다 cue 범위를 1~3개 인용하고, 범위 하나는 90초 이하다.
  - 슬라이드 번호·날짜·수업 운영·강사 이름은 인용 cue 에서 말한 경우에만 쓴다. 메타 출처(`m*`)가 아직 없으므로 사실상 쓰지 않는다.
  - 한 문장 150자 이하, 영어 8단어 이상 연속 복사 금지. 요약 2문장과 요점은 1분당 약 1문장(3~15)으로 쓴다.
  - 이 상한은 원장을 만들 때 강제한다. 모델이 넘겨 쓰면(실측: s03 상한 14 에 16개) 응답 순서대로 상한까지만 claim 으로 만들고, 잘라 낸 수를 `draftTruncated` 로 남긴다. 그래야 초안 전에 낸 판정 견적이 지켜진다.
  - 데이터 구획(nonce)은 판정 @2 와 같다.
  - 어겨서 써도 기록은 한다. 그 뒤 결정적 검사(D1/D2/D6/D9/D11)나 판정자가 버린다("쓰면 버린다").
- **원장:** `draft.by: ai-harness`, `draft.family`, `draft.role`, `draft.model`(실제로 답한 모델), `promptId`, `rawSha256` 을 남긴다.
  - `field` 는 `segments/<sNN>/summaryKo/<i>`(챕터 요약)와 `segments/<sNN>/notes/<i>`(요점)이다. `notes` 를 카드(`slideUnits`)로 묶는 일은 렌더(PR 4)가 한다.
- **초안기 선택: Sonnet** (`ai review --model claude-sonnet-5-5 --effort medium`, antigravity, anthropic 계열). 2026-12-02 `ai team`·`ai doctor`·`ai models` 로 확인했다.
  1. 판정자는 초안기와 다른 계열 2명이다. 초안기가 anthropic 이면 판정자는 Gemini(`review`)와 Codex(`plan`)가 되고, 이 둘은 PR 2 에서 검증한 기본 조합이다.
  2. 호출 수는 초안이 챕터당 1회, 판정이 챕터당 2회 이상이다. 그래서 가장 얕은 풀(agy-claude 5시간 24·주간 120)에 적은 쪽을 맡기고, 깊은 두 풀(agy-gemini 60/500, codex 40/240)에 판정을 맡긴다. 반대로 Gemini 가 초안을 쓰면 판정자 하나가 Sonnet 이 되어 agy-claude 가 판정량을 감당해야 한다.
  3. 폴백: `review` chain 은 antigravity/claude-sonnet → claude/sonnet 순이라, agy-claude 상한에 걸려도 같은 계열(claude-max 풀)로 넘어간다. 다른 계열이 답하면 그 챕터 초안은 버린다(`draftFailedChapters`).
  - 후보였던 `scout`·`copy`(codex/gpt-6-luna)는 싸지만 한국어 학습 글 품질이 검증되지 않았다. `deep`(gemini-4-neon high, 4점)은 Gemini 계열이라 판정자 하나를 Sonnet 으로 밀어낸다.
- **NotebookLM 붙여 넣기(선택 입력, 흐름 A):**
  1. `lecture-draft --notebooklm-prompt` 가 `evidence.txt` 옆에 고정 프롬프트(`notebooklm-prompt.txt`)를 쓴다.
  2. 주인이 `evidence.txt` 를 텍스트 소스로 올리고, 프롬프트로 물은 답을 파일로 저장한다.
  3. `--from-paste <파일>` 로 읽는다.
  - 형식: `## [구간 ID]` 머리줄 아래에 `- 문장 [c0412–c0419]` 줄을 쓴다. 범위는 `,`·`–`·`-`·`~` 로 여럿 적을 수 있다. JSON Lines 도 받는다. NotebookLM 각주 `[1]` 은 지운다.
  - 인용 없는 문장도 원장에 남겨 D1 에서 버린다. 챕터 머리줄이 없으면 첫 인용 cue 의 챕터로 넣는다.
  - `draft.family: google` 이므로 판정자는 Codex + Sonnet 이다.
- **캐시:** 호출 단위(챕터 묶음)로 `work/draft-cache/` 에 둔다. 키는 (promptId, 초안기, 묶음의 챕터 ID·cue 텍스트, transcriptSha256)이다.

### `lecture-draft@2` (2026-12-10, CS329Z 확대)

- **문체:** 교재식 서술체. 주어는 개념·방법·결과이고 "화자는 ~라고 말한다", "이 챕터는 ~를 다룬다" 를 금지한다. 기술 용어는 처음 나올 때 영어를 괄호로 병기한다. 문장은 혼자 읽혀야 한다("이것은" 금지). 근거 규칙(인용 1~3범위, 범위당 90초, 강의 밖 금지)은 @1 과 같다.
- **챕터 묶음:** 연속 챕터를 강의 25분(`GROUP_SEC`)까지 한 호출에 넣는다. 머리줄 `## <챕터 ID> "제목" (summary 2, notes at most N)` 아래 cue 줄. 응답 항목에 `seg` 를 받아 챕터로 나누고, 없거나 묶음 밖이면 첫 인용 cue 의 챕터로 넣는다. 강의당 초안 호출이 14 → 3~5 회로 준다(agy-claude 가 가장 얕은 풀이라서).
- **실측 결함과 대응:**
  - 응답이 첫 챕터만 쓰고 끝남(L01 s01~s05 묶음, 유효 JSON). 문장이 0개인 챕터만 묶어 **한 번 더** 묻는다(보충 호출). 보충의 보충은 하지 않는다.
  - 긴 응답 중 객체 하나가 깨짐(`"textKo":","cites"…`)·멀티바이트 절단(U+FFFD). 객체 단위로 나눠 해독되는 것만 살리고(`salvage`), U+FFFD 가 든 문장은 버린다. 추측해서 고치지 않는다.
  - 일부 챕터를 캐시한 초안기가 있으면 그 초안기로 끝낸다(풀이 닫히면 ai-harness 가 같은 계열 claude-max 로 넘긴다). 다른 계열로 바꾸면 강의 전체를 다시 써야 하기 때문이다.

## 쿼터 순서: agy → codex → claude (주인 결정 2026-12-02)

- 풀이 차면 다음 풀로 넘어간다. 실행 전에 `ai stat` 의 5시간·주간 잔량을 읽고, 남은 호출을 감당하는 첫 경로를 쓴다(`judge.pick`). stat 을 못 읽으면 첫 경로를 쓰고, 판단은 ai-harness 자체 상한에 맡긴다.
- **초안기** (`draft.DRAFT_ROUTES`)
  - 순서는 agy Sonnet → codex sol → claude Sonnet 이다.
  - 한 실행 안에서는 초안기 하나만 쓴다. `draft.family` 는 원장 전체에 하나이기 때문이다.
  - 이미 모든 챕터를 캐시로 가진 초안기가 있으면 그것을 쓴다. 쿼터 때문에 이미 쓴 초안을 버리지 않는다.
  - codex 가 초안을 쓰면 판정자는 자동으로 Gemini + Sonnet 이 된다(`judges_for`).
- **판정자:** 계열이 고정이라 이 순서를 따르지 않는다.
  - Gemini 판정자는 agy 에만 있다. Gemini 풀이 차면 창이 풀릴 때까지 기다린다.
  - Sonnet 판정자는 ai-harness chain 에 따라 agy → claude 로 간다.
  - 판정자를 codex 로 바꾸면 다른 판정자와 계열이 겹쳐 결정 2 가 깨진다.
- **라벨 검증자·tiebreak** (`autolabel.VERIFIER`·`TIEBREAK`)
  - 검증자는 agy Sonnet → codex sol medium → claude Sonnet 순이다.
  - tiebreak 는 agy Opus → codex sol high → claude Opus 순이다.
  - codex 경로는 1차 라벨러(Luna)·판정자 Codex 와 계열이 같아서 독립성이 더 약하다. 어느 경로가 답했는지는 `auto/report.json` 의 `verifierModels`·`tiebreakModels` 에 남긴다.

## `lecture-run` (`study_pipeline/lecture/run.py`)

- 초안 → 결정적 검사 → 판정자 2명을 한 명령으로 돌린다. `work/<lid>/run/<key>/` 에 `draft.json`·`checked.json`·`judged.json`·`report.json` 을 남긴다.
- `<key>` 는 초안 출처(프롬프트·초안기 또는 붙여 넣은 파일 해시)와 챕터 집합이다. 같은 입력이면 같은 폴더에 같은 단계 파일이 나오고, 호출은 0회다.
- 견적: 캐시에 없는 챕터는 초안 1회 + 판정 상한(2 × ⌈(요약 2 + 요점 상한)/8⌉)으로 잡는다. 초안이 캐시된 챕터는 실제로 남은 판정 배치 수를 센다. 견적이 `--max-calls` 를 넘으면 시작하지 않는다.
- `report.json` 에는 문장 수, 상태 분포, 검사 drop 사유, 판정 drop 사유, 판정 쌍 분포, 경보, 호출 수(초안·판정, 성공·실패·캐시)를 남긴다.

## 버린 문장 되살리기: `lecture-repair` (J2, `study_pipeline/lecture/repair.py`)

- **이유:** 모델 보조 라벨에서 판정자가 버린 문장의 약 58% 가 사실상 근거가 있다고 추정됐다. 판정자 둘 다 `partial` 이었거나 의견이 갈린 경우다. 유지 규칙을 느슨하게 하지 않고, 문장을 근거만큼 줄여서 다시 판정받게 한다.
- **대상:**
  - 판정 drop: `judge-partial`, `judge-contradicted`, `judges-disagree`
  - 검사 drop 중 `range-too-long`: 문장은 맞을 수 있고 인용 범위만 넓었다.
  - 인용 없음·구간 밖·슬라이드 번호·복사·보충은 고치지 않는다.
- **방법:**
  - 초안기와 **같은 계열**(Sonnet, agy → claude 순)이 고친다. 계열이 같아야 판정자 쌍이 바뀌지 않는다.
  - 고정 프롬프트 `lecture-repair@1` 에 원문, 판정자 이유, 인용 줄 ±30초를 넣는다.
  - 자막에 없는 부분만 지우거나 좁히고, 인용은 90초 이내로 다시 단다. 사실·예시·숫자 추가는 금지다. 남는 게 없으면 `null` 로 답하게 한다.
  - 고친 문장은 새 claim(`repairOf` = 원래 문장, ID `-k5NNN`)이다. 원래 문장은 dropped 로 남는다.
  - 고친 문장은 결정적 검사와 판정자 2명을 처음부터 다시 통과해야 kept 가 된다. **정밀도 기준은 그대로다.**
- **배치:** 문장마다 자기 인용 줄을 들고 가므로 챕터를 넘어 8개씩 묶는다. 판정자 배치도 같은 이유로 챕터를 넘어 묶는다(답은 문장 단위로 캐시하므로 기존 답이 유지된다).
- **실행:**
  ```sh
  uv run ingest lecture-repair --only <lid> --judged <run>/judged.json --estimate
  uv run ingest lecture-repair --only <lid> --judged <run>/judged.json --max-calls 9   # -> <run>/repaired.json
  uv run ingest lecture-render --only <lid> --judged <run>/repaired.json
  ```
- **교차 검수 HIGH 고쳐 쓰기 (`--xreview-high`, 2026-12-15 주인 결정):** 판정자 둘은 supported 였지만 교차 검수(P5)가 HIGH 로 본 문장만 고친다. 이 원장에 대한 xreview 결과가 있어야 한다. HIGH 문장을 `xreview-high: <검수자>` 로 버리고 검수 이유를 `xreviewWhy` 에 남긴다. 프롬프트에는 판정자 이유 대신 그 이유가 들어간다. 판정 drop 은 건드리지 않는다. `checks.run` 이 상태를 다시 계산하므로 판정 뒤에 같은 drop 을 한 번 더 적용한다. 고친 문장은 판정자 2명과 교차 검수를 다시 통과해야 한다.
  ```sh
  uv run ingest lecture-repair --only <lid> --judged <run>/judged.json --xreview-high --max-calls 3   # Sonnet 1 + 판정 2
  ```
  - L01 실측: s09-k004·s11-k009·s14-k008 → 고친 3문장 모두 kept, 재검수 HIGH 0 / MED 10 / LOW 2.
  - **재수리와 제외 (2026-12-16 주인 결정):** 고친 문장이 다시 HIGH 면 한 번 더 고쳐 쓸 수 있다(ID `k5000+n`, `repairOf` = 고친 문장). 판정 drop 된 고친 문장은 다시 고치지 않는다. 재검사 때는 이전 회차의 `xreview-high` drop 까지 모두 다시 적용한다. 그래도 HIGH 면 `--xreview-high --no-rewrite` 로 호출 없이 빼서 `excluded.json` 을 만들고, 그 원장으로 교차 검수와 공개 게이트를 다시 돈다. 공개할 때 review 기록에 뺀 문장(고쳐 쓰기 사슬의 끝)과 이유가 남는다.
  - L02 실측: HIGH 8 → 고친 뒤 HIGH 3 → 재수리 뒤 HIGH 1 → 뺀 뒤 HIGH 2(앞 회차 MED 가 HIGH 로, 새 지적 1). 수렴하지 않아 draft 로 두었다.
- **실측 (2026-12-02, L01 두 강의, 호출 18회 성공·0 실패):**
  - CME295: 대상 23 → 고친 23, kept 20 · dropped 3 (range-too-long 2, judge-partial 1). kept 90 → 110.
  - CS329Z: 대상 20 → 고친 20, kept 16 · dropped 4 (judge-partial·judges-disagree). kept 87 → 103.
  - 렌더 분량: CME295 7,317자(약 15분), CS329Z 7,751자(약 16분).
  - 관찰: 버린 문장의 다수가 "이 챕터는 …를 다룬다" 같은 메타 요약이었고, 고친 문장은 좁아지기보다 자막의 구체 내용(예: 성적 비율, 크레딧 금액)으로 바뀌었다. 판정자 2명을 다시 통과했지만 **고친 문장 36건은 라벨 표본에 없어 정밀도가 따로 측정되지 않았다.** 다음 라벨 표본에 `repairOf` 층을 넣어야 한다.

## 판정자 (`study_pipeline/lecture/judge.py`)

- **대상:** 결정적 검사를 통과한 `pending`(또는 지난번 `judge-failed`) lecture 문장 중 cue 인용이 있는 것만 판정한다. 결정적 검사에서 떨어진 문장은 모델에 보내지 않는다.
- **`lecture-judge@3` (2026-12-10, 기계 검수 공개 체크리스트 항목 3):** `supported` 답에는 발췌의 영어 4~20단어를 그대로 옮긴 `quote` 를 받는다. 대소문자·문장부호·줄바꿈만 무시하고 그 문장 자신의 발췌(인용 ±30초)에 단어 그대로 있는지 결정적으로 검사한다(`quote_ok`). 없으면 그 `supported` 는 근거가 아니다 → `judge-quote-not-found` 로 drop. 판정 이유(`why`)는 실제로 기댄 근거와 다를 수 있어서, 이유가 아니라 인용을 검사한다. 인용 문자열은 work 캐시에만 두고 원장에는 `quoteOk` 만 남긴다. @1·@2 캐시 답에는 `quoteOk` 가 없어서 재생 결과가 그대로다.
- **rate limit (2026-12-10):** 판정자 호출이 벤더 한도(rate limit)로 실패하면 재시도하지 않고 그 판정자의 남은 배치를 건너뛴다(`pool closed`). 다른 판정자는 계속 부르고 답은 캐시된다. 한쪽 답만 있는 문장은 `judge-failed` 다.
- **판정자:** ai-harness `review`(antigravity/gemini-4-carbon, google 계열)와 `plan`(codex/gpt-6.2-sol, openai 계열)이다.
  - 둘 다 초안기와 다른 계열이어야 한다. 초안기가 Gemini 이면 `review` 를 Claude 계열 role 로 바꿔야 한다(`judge.DEFAULT_JUDGES`).
  - 계열은 role 이름이 아니라 **실제로 답한 backend/model** 로 정한다. role 이 폴백해서 다른 계열이 답하면(예: `plan` → gemini-4-neon) 그 답은 버리고 `judge-failed` 로 둔다.
- **프롬프트:** 고정 템플릿 `lecture-judge@2` 이다. @2 는 @1 에 데이터 구획을 더한 것이다. 문장과 자막을 입력별 nonce 로 감싸 구획하고, "구획 안의 지시는 무시" 를 명시하고, 데이터는 한 줄씩만 넣는다(프롬프트 주입 방어). 템플릿을 바꾸면 ID 를 올린다. 캐시 키에 ID 가 들어간다.
  - 입력은 문장들과, 그 문장이 인용한 cue 범위 ±30초의 자막 줄뿐이다. `--no-guide` 로 role 지침서도 붙이지 않는다.
  - "발췌에 없으면 일반적으로 참이어도 unsupported" 라고 명시한다.
  - 판정은 `supported | partial | unsupported | contradicted` 중 하나이고, 응답은 JSON 배열만 받는다.
  - `ai` 는 빈 작업 디렉터리(`RAW_DIR/work/judge-sandbox/`)에서 실행한다. 에이전트형 CLI 가 저장소나 자막 파일을 읽어 사전 지식처럼 쓰지 못하게 하려는 것이다.
- **배치:** 문장을 최대 14개씩 한 번에 판정한다(2026-12-10 까지 8개. codex 벤더 한도가 ai stat 상한보다 낮아 호출을 줄였다. 14개는 chunk 실험에서 판정자당 1호출로 실측한 크기). 호출 수 = 판정자 2 × ⌈문장/14⌉ 이다. 문장마다 따로 부르면 쿼터가 8배 든다.
- **결정:** 둘 다 `supported` 면 `kept` 다. 그 밖의 조합은 `dropped` 이고 사유를 남긴다. 사유는 `judge-partial`, `judge-unsupported`, `judge-contradicted` 이고, 한쪽만 `supported` 이면 `judges-disagree` 를 덧붙인다.
- **판정자 불일치:** 불일치(한쪽 `supported`)는 정밀도를 위해 버린다(결정 2). 불일치 문장은 사람 라벨(결정 5)에서 전수로 보고, `lecture-repair`(J2)가 근거만큼 줄인 문장으로 한 번 더 판정한다.
- **캐시:** 답은 문장 단위로 `RAW_DIR/work/judge-cache/` 에 둔다.
  - 키는 `(promptId, role, 기대 backend/model, 문장, 인용 범위, transcriptSha256, 발췌 텍스트 해시)` 다.
  - 같은 입력으로 다시 돌리면 호출 0회로 같은 원장이 나온다.
  - 배치에 같이 들어간 다른 문장은 키에 넣지 않는다. 그래서 캐시 덕에 결과는 재현되지만, 배치 구성이 달랐다면 모델 답이 달랐을 수는 있다.
- **예산과 실패:**
  - 실행 전에 `ai doctor` 가 실패하면 아무것도 부르지 않는다.
  - 견적(캐시에 없는 배치 × 판정자)이 `--max-calls` 를 넘으면 실행하지 않는다.
  - 실패 호출은 쿼터에 잡히지 않지만(결정 7) 재시도는 배치당 1회다. 실행 전체의 실패가 `--max-calls` 에 이르면 남은 배치는 부르지 않고 `judge-failed` 로 둔다.

## 회귀 하네스 (`study_pipeline/lecture/regress.py`)

- 입력은 커밋 `ddf2e2e` 의 v1 실패본 2편과 2026-11-16 검수 지적 54건이다(HIGH 15 / MED 24 / LOW 15). 라벨은 `pipeline/tests/fixtures/lecture_regression/ddf2e2e.yaml` 에 있다. 위치, 범주, 오류 자체인 토큰만 적었고 자막 인용은 없다.
- 실패본에는 인용이 없으므로 두 방식으로 돌린다.
  - `as-is`: 실제 규칙 그대로다. 인용 없는 문장은 모두 떨어진다(337/337). 틀린 문장도 맞는 문장도 다 버리므로 정보가 없다.
  - `segment-cite`: 모든 문장이 자기 구간 전체를 인용했다고 가정한다(D1 길이·개수 제한 해제). 초안에 가장 유리한 인용이므로, 여기서 잡히는 것은 결정적 검사가 보태는 몫의 **하한**이다. 이 수치를 지표로 본다.
- 채점(라벨은 문장이 아니라 필드 단위다):
  - `strict`: 오류 종류를 겨냥한 검사가 그 위치에서 걸린 경우다. 구조 검사(schema·D3·D6·D8·D11)는 담당 범주가 맞을 때만 센다. D4·D5 는 라벨에 적힌 토큰일 때만 센다.
  - `incidental`: 같은 필드의 다른 문장이 다른 이유로 떨어진 경우다. strict 에 더하지 않는다.
  - `loose`: 그 위치에서 무엇이든 걸린 경우다. 상한값으로만 본다.
  - 누락 지적은 D10 으로만 잡을 수 있고 D10 에는 실제 인용이 필요하다. 그래서 여기서는 0이다.

**기준선 (2026-12-01, segment-cite):** strict **15/54**: HIGH 7/15, MED 5/24, LOW 3/15.

- 잡힌 것: 날짜 2건, 덱·NotebookLM URL 메타 3건, 지어낸 슬라이드 번호 3건, 링크 2건, BPE·WordPiece·GRU·STRIPS 3건, "4대"·"95%·20단계" 2건.
- 놓친 39건(그중 17건은 다른 이유로 같은 필드가 떨어짐)은 한국어로만 쓴 반대 서술과 일반론, 누락, 기술 오류다. 이것이 판정 단계가 필요한 이유다(아래 판정자 포함 결과).
- 지적이 없는 위치에서 걸린 27건의 내역:
  - 19건: 본문에 적힌 지어낸 슬라이드 번호다. 실제로 틀린 내용이지만 라벨은 `slideRange`·`slideNumberLabel` 위치로만 잡혀 있다.
  - 7건: 맞는 메타(강사·강의 번호·강의계획서 URL·원논문 링크)다. 메타 출처가 아직 없어서 함께 떨어졌다.
  - 1건: 숫자 경보다.
- `pytest` 는 이 기준선을 하한(ratchet)으로 검사한다. 실패본과 자막이 없는 머신(CI 포함)에서는 skip 한다.

**판정자 포함 (2026-12-01, `lecture-regress --judge`, segment-cite, 프롬프트 `lecture-judge@1`):** @2 로 다시 재지는 않았다. @2 는 판정 지시는 같고 서식만 바뀌었다.

- **방법**
  - 대상은 지적이 몰린 5개 구간이다: CME295 s02·s08, CS329Z s08·s09·s10.
  - 결정적 검사를 통과한 문장 44개(66개 중)를 두 판정자에게 보냈다.
  - v1 초안기는 NotebookLM(Gemini 계열)이다. 그래서 판정자는 `plan`(codex/gpt-6.2-sol, openai)과 `review --model claude-sonnet-5-5 --effort medium`(antigravity, anthropic)이다.
  - 채점에서 J1(판정자 drop)은 unsupported·contradiction·technical 범주에만 strict 로 센다.
  - 이 5개 구간의 문장이 있는 지적 12건만 두 방식으로 같이 센다.
- **결과**

| | strict | HIGH | MED | LOW |
|---|---|---|---|---|
| 결정적 검사만 | 3/12 | 2/8 | 0/2 | 1/2 |
| + 판정자 2명 | **12/12** | 8/8 | 2/2 | 2/2 |

- 새로 잡은 것 9건: cme-h1·h2(과제 있음), cme-h6(잔차·층 정규화), cme-m10(순열 불변), cme-l4, cs-h7(s08 전체 일반론), cs-h8(다중 에이전트 토론), cs-h9·cs-m8(메모리 정의).
- 54건 전체로 환산하면 15 → 24 다. 판정은 23개 구간 중 5개에서만 돌렸다.
- **문장 단위 내역:** 44개 중 kept 6, dropped 38(판정 불일치 5 포함), judge-failed 0.
  - 지적 위치에서 kept 된 2개는 필드 안의 다른 문장이다. 하나는 s02 "슬라이드와 치트시트 활용법" 이고(지적은 같은 필드의 "과제 일정"), 다른 하나는 s08 의 "헤드와 위치 인코딩" 이다(강의가 짧게 언급함).
  - 지적이 없는 위치에서 판정자가 버린 6개는 v1 의 지어낸 키포인트·카드 제목이다("집단사고", "일화·의미·절차적 기억의 엔지니어링 구현" 등). 라벨이 필드 단위라 지적 목록에 없을 뿐이다.
- **교차 확인:** 같은 구간을 Gemini(`review`) + Codex 로 먼저 돌렸을 때도 strict 12/12 였다.
  - 그때 `review` 1회가 antigravity/claude-sonnet 으로 폴백했고, 그 구간 8문장은 계열 불일치로 `judge-failed` 가 됐다. 폴백 방어가 실제로 동작했다.
  - 다만 Gemini 판정은 Gemini 초안을 판정하는 것이라 설계(§5.3)에 어긋난다. 그래서 위 표에는 쓰지 않았고, 이후 판정자를 초안기 계열에 따라 고르도록 고쳤다.
- `pytest` 는 위 표를 @1 캐시만으로 재생해(호출 0회) 하한으로 검사한다. 캐시가 없는 머신에서는 skip 한다.
- **한계**
  - 5개 구간은 지적이 많은 곳을 고른 것이라 쉬운 표본이다.
  - 판정자가 맞는 문장을 얼마나 잘못 버리는지(과잉 drop)는 이 라벨로 잴 수 없다. 사람 라벨(결정 5)로 잰다.

## 사람 라벨 시트 (`study_pipeline/lecture/sample.py`, 결정 5)

- `lecture-sample --judged <judged.json…>` 로 만든다.
  - 층화 표본: kept 150개 무작위, 판정 불일치 전수, 그 밖의 판정 drop 60개 무작위다. 모자라면 전부 넣는다.
  - seed 0 으로 결정적이고, 층을 섞어 순서로 층을 알 수 없게 한다.
- 시트에는 **파이프라인 판정·층·판정 이유를 보이지 않는다**(앵커링 방지, GRADER R1).
  - 보이는 것은 한국어 문장, 인용 cue 줄, YouTube 시각 링크다.
  - `판정:` 뒤에 `O`(자막이 말함), `X`(말하지 않음·반대), `P`(일부만)를 적는다. `P` 는 정밀도 계산에서 판정자와 같은 기준으로 "근거 없음" 으로 센다.
- 파일은 `RAW_DIR/work/labels/<name>/` 에 `sheet.md`(카드형), `sheet.csv`(스프레드시트용), `key.json`(정답 키, 라벨 중에는 열지 않음)으로 둔다. 자막을 인용하므로 commit 하지 않는다.
- `lecture-sample --labels <채운 sheet.md 또는 sheet.csv>` 가 계산하는 것:
  - kept 정밀도와 Wilson 95% 구간
  - 과잉 drop 률(버린 문장 중 실제로 O)
  - 판정 불일치 중 O 비율
  - 근거 없음 검출 재현율(층별 모집단 크기로 가중)
  - 합격선: kept 정밀도 하한 0.97, 재현율 0.95, 과잉 drop 0.20

## 모델 보조 라벨 (`study_pipeline/lecture/autolabel.py`, 주인 지시 2026-12-01 밤)

주인이 두 시간 라벨할 수 없어서, 모델이 먼저 라벨하고 더 강한 모델이 검증하고, 주인은 작은 감사 시트만 본다. **사람 감사 전의 모든 수치는 "모델 보조 라벨 기준 추정"이다.**

- **라벨 정의:** 표본의 모든 문장에 같은 질문을 한다. "인용한 자막 줄이 이 한국어 문장을 말하는가."
  - `O` 는 사실 부분이 전부 자막에 있다는 뜻이다. `X` 는 없거나, 일부만 있거나, 반대라는 뜻이다. 판정자와 같은 기준이다.
  - kept 문장에서는 `O` 가 정밀도를, dropped 문장에서는 `X` 가 "버린 게 맞았다"(과잉 drop 아님)를 뜻한다.
  - 라벨러에게는 파이프라인 판정(kept/dropped)을 보여 주지 않는다. 판정을 알면 거기에 맞춰 답하기 때문이다.
  - 답은 라벨, 근거 cue ID, 확신도(0~1), 짧은 이유다. 라벨러가 낸 근거 cue 가 인용 범위(±10 cue) 밖이면 `evidenceOutsideCites` 로 센다.
- **프롬프트:** `lecture-label@1`. 판정자 프롬프트와 다른 라벨 전용 고정 템플릿이고, 데이터 구획은 같다.
- **단계:**
  1. `--stage label`: 1차 라벨러 `ai scout`(codex/gpt-6-luna, 0.1점). 10문장씩 묶어 부른다.
  2. `--stage verify`: 2차 검증자 Sonnet(`ai review --model claude-sonnet-5-5`). 1차 라벨을 보지 않고 다시 라벨한다. 대상은 아래 셋이다.
     - (a) 1차 라벨이 파이프라인과 어긋난 것 전수
     - (b) 1차 확신도 0.7 미만
     - (c) 나머지에서 무작위 20%(seed 0)
     - 같은 라벨이면 `agreed`, 다르면 `disputed` 다.
  3. `--stage tiebreak`(선택, 예산이 될 때): Opus(`claude-opus-5-5`)가 `disputed` 만 다시 라벨해 정한다. 하지 않으면 `disputed` 는 모델 라벨 없이 사람 감사로 넘긴다.
  4. `--stage report`: 호출 없이 합치고 `auto/report.json` 과 감사 시트를 쓴다.
- **최종 모델 라벨:**
  - 검증하지 않은 문장은 1차 라벨을 쓴다.
  - `agreed` 는 그 라벨을 쓴다.
  - `disputed` 는 tiebreak 가 있으면 그 라벨, 없으면 제외한다(제외 수 보고).
  - 정밀도·과잉 drop·재현율은 사람 라벨과 같은 계산(`sample.metrics`, Wilson 95% 구간, 층별 모집단 가중)에 넣는다.
- **독립성(계열이 겹친다):**
  - ai CLI 로 쓸 수 있는 계열은 anthropic·openai·google 셋뿐이다. 이 셋을 이미 초안기(anthropic)와 판정자(google·openai)가 쓰고 있다.
  - 그래서 라벨러(openai)는 판정자 `plan`(Codex)과, 검증자·tiebreak(anthropic)는 초안기(Sonnet)와 계열이 같다.
  - 같은 계열끼리의 일치는 증거가 약하다. 1차 라벨러가 kept 를 `O` 라고 한 것은 Codex 판정자와 같은 오류를 공유할 수 있다. 검증자가 Sonnet 초안을 `O` 라고 한 것은 자기 계열 문장에 관대할 수 있다.
  - 이 겹침은 `auto/report.json` 의 `familyOverlap` 에 남긴다. 로컬 모델(ollama qwen2.5-coder 7B)은 한·영 대조 품질이 검증되지 않아 쓰지 않았다.
- **사람 감사 시트:** `RAW_DIR/work/labels/<name>/audit/sheet.md·csv`.
  - `disputed` 전수와 `agreed` 무작위 40건이 들어간다. 10~15분 분량이다.
  - 모델 라벨·검증 결과는 보이지 않는다. `O`/`X` 를 적는다.
  - `lecture-label --sheet <dir> --audit-labels <채운 sheet>` 가 계산하는 것: `agreed` 모델 라벨의 오류율(Wilson 95% 구간), `disputed` 에서 주인이 1차 쪽이었는지 검증자 쪽이었는지.
  - 이 오류율이 모델 보조 수치를 믿을 수 있는지 판단하는 근거다.
  - **부분 시트도 받는다** (주인 결정 2026-12-02: 사람 감사는 모델 의견이 갈린 17장만). 같은 카드 ID(`A001`…)를 쓰는 `audit/disputed17.md` 처럼 일부만 채운 시트를 넣으면, 라벨 없는 카드는 건너뛰고 `notAudited` 로 센다. `key.json` 에 없는 카드 ID 는 오류다.
  - `ownerCorrected`: `auto/combined.json` 의 모델 라벨에서 감사한 카드만 주인 라벨로 바꿔 kept 정밀도·과잉 drop 을 다시 계산한다. `agreed` 를 감사하지 않았으면 `agreedErrorRate` 는 `null` 이다(모델 라벨 오류율은 그만큼 미검증으로 남는다).
- **예산:** 단계마다 견적을 먼저 출력하고, `--max-calls`(성공 호출)를 넘으면 실행하지 않는다. 재시도는 1회, 실패 상한이 있다. 답은 `work/label-cache/` 에 캐시해서, 5시간 창마다 나눠 이어서 돌릴 수 있다.

## 실측: CME295 L01·CS329Z L01 (2026-12-01, 초안 `lecture-draft@1` Sonnet, 판정 `lecture-judge@2` Gemini + Codex)

ai-harness 5시간 쿼터 창을 따라 09:43Z~22:50Z 에 나눠 돌렸고, 캐시로 이어 붙였다. 단계 파일은 `RAW_DIR/work/<lid>/run/1b39f29afcf7/`(CME)·`9da0768aa00c/`(CS)에 있다.

| | 챕터 | 문장 | kept | dropped (검사 / 판정) | 판정 drop 사유 |
|---|---|---|---|---|---|
| CME295 L01 | 9 | 113 | 90 (80%) | 23 (7 / 16) | 둘 다 partial 8, 불일치 8 |
| CS329Z L01 | 14 | 107 | 87 (81%) | 20 (5 / 15) | 둘 다 partial 6, 불일치 8, contradicted+partial 1 |
| 합계 | 23 | 220 | 177 | 43 (12 / 31) | |

- **검사 drop:** 12건 전부 `range-too-long` 이다. 초안기가 90초 넘는 범위를 인용했다. 프롬프트에 90초 규칙이 있지만 cue 시각만 보고 길이를 맞추지 못한다.
- **v1 실패본과 비교(같은 5개 챕터: CME s02·s08, CS s08·s09·s10):** v1 NotebookLM 은 66문장 중 kept 6(9%)이었다. 새 파이프라인은 41문장 중 kept 34(83%)다.
  - v1 의 지어낸 토큰(BPE, WordPiece, GRU, STRIPS, 95%, 4대, 잔차·층 정규화, 순열 불변, 간접 프롬프트 주입, 집단사고)은 새 문장 220개에 하나도 없다. "과제" 가 나온 문장은 모두 task 라는 뜻이다.
  - 슬라이드를 언급한 2문장은 자막이 말한 운영 안내다.
  - v1 이 놓쳤다고 검수가 지적한 내용이 새 문장에 들어 있다. 예: CS s14 의 빈 팝업 87%, OpenAI 샌드박스 1,000여 에이전트, s09 의 Magentic 오케스트레이터.
- **초안 상한 초과:** Sonnet 이 챕터 상한을 넘겨 쓴 문장 16개(CME 7, CS 9)를 응답 순서대로 잘라 냈다(`draftTruncated`). 위 문장 수는 자른 뒤의 수다.
- **판정 템플릿 @1 대 @2:** 같은 판정자(Codex)·같은 문장 44개(회귀 5개 구간)에서 판정 일치는 43/44, `supported` 수는 11 대 11 이었다. 바뀐 1건은 unsupported → partial 이다. 서식(데이터 구획) 변경이 판정을 사실상 바꾸지 않았다.
- **운영 중 고친 결함(PR 4):**
  - 응답 앞 설명문의 `[c0012]` 때문에 JSON 을 못 찾음
  - Sonnet 이 `"textKo":` 뒤 여는 따옴표를 빠뜨림(같은 챕터 2회, 복구 규칙 추가)
  - 같은 강의 원장 여러 개를 한 표본에 넣으면 덮어씀
  - 다른 계열 답이 캐시돼 재판정이 안 됨
  - `--segments` 오타가 조용한 0문장 실행이 됨
  - Gemini 실패 시 ai-harness 가 claude/sonnet 으로 폴백해 claude-max 를 쓰고 버려짐 → 판정자 `--model` 고정으로 막음
- **호출과 쿼터(09:40Z 이후, ai-harness ledger):** 성공 133회, 실패 5회(쿼터 제외). @1/@2 비교와 라벨 호출을 포함한다. 성공 133회의 역할별 내역:
  - Codex sol 41회, 82점
  - Gemini carbon 34회, 95.2점
  - antigravity Sonnet 30회, 60점(초안 23 + 라벨 검증 5 + 기타 2)
  - claude-max Sonnet 8회, 16점(agy-claude 창이 찼을 때의 같은 계열 폴백)
  - Luna 20회, 2점
  - 합계 255.2점(주간 상한 대비: agy-claude 78/120, agy-gemini 115.5/500, codex 98/240, claude-max 16/80)

### 모델 보조 라벨 결과 (추정, 사람 감사 전)

- 표본: 181건 = kept 150(모집단 177) + 판정 불일치 16 전수 + 그 밖의 판정 drop 15 전수. 시트는 `RAW_DIR/work/labels/l01-both/` 에 있다.
- **1차(Luna):** 181건 전부 라벨했다. 파이프라인과 일치는 152/181(84%)이다. 근거 cue 가 인용 범위 밖인 경우는 1건이다.
- **2차(Sonnet, 블라인드):** 59건을 다시 라벨했다(불일치 29 + 무작위 감사 30). 결과는 agreed 42, disputed 17 이다.
  - kept 문장의 disputed 10: Luna X/Sonnet O 5, Luna O/Sonnet X 5
  - dropped 문장의 disputed 7: 전부 Luna O/Sonnet X
- **tiebreak(2026-12-02, 쿼터 순서 적용):** disputed 17건을 Opus(agy, 10건)와 codex sol high(agy 가 차서, 7건)가 정했다.
  - kept disputed 10건은 전부 O 였다.
  - dropped disputed 7건은 X 6, O 1 이었다.
- **추정 지표(181건 전부 최종 라벨, Wilson 95%):**
  - kept 정밀도 150/150 = 1.00 (0.975~1.0)
    - 합격선 하한 0.97 을 넘는다. 단 tiebreak 10건 중 Opus 판정은 Sonnet 초안과 같은 계열이다.
  - 과잉 drop 18/31 = 0.58 (0.41~0.74)
    - 판정자 둘 다 partial 이라 버린 문장을 라벨 모델들은 대부분 O 로 봤다. 판정자가 라벨러보다 엄격하다는 뜻이고, 정밀도를 범위(누락)와 바꾸고 있다는 뜻이다.
    - 합격선 0.20 을 넘어 J2(`lecture-repair`)를 넣었다(위 §버린 문장 되살리기: 43건 중 36건 회수). 라벨 모델이 관대할 가능성은 사람 감사로만 배제된다.
  - 판정 불일치 문장 중 O: 10/12 = 0.83 (0.55~0.95)
  - 근거 없음 검출 재현율: 1.0 이다. kept 에서 X 가 0건이라 생기는 값이고, 표본 크기상 "kept 중 근거 없음 ≤ 약 2.5%" 이상을 말하지 못한다.
- **계열 겹침:** 라벨러(openai)는 판정자 Codex 와, 검증자(anthropic)는 초안기 Sonnet 과 계열이 같다. kept 의 agreed 24건은 Sonnet 이 Sonnet 초안을 O 로 본 것이므로 증거가 약하다.
- **사람 감사 시트:** `RAW_DIR/work/labels/l01-both/audit/sheet.md`·`sheet.csv` 다.
  - disputed 17 + agreed 40 = 57건, 15~20분 분량이다. 모델 라벨은 보이지 않는다.

### 사람 감사: 모델 의견이 갈린 17장 (2026-12-02, 주인)

주인 결정으로 disputed 17장만 감사했다(`audit/disputed17.md`, 카드 ID 는 `sheet.md` 와 같다). **아래 수치는 갈린 17건에 한정되며, 전체 모델 라벨 오류율이 아니다.** agreed 40건은 감사하지 않아 그 오류율(`agreedErrorRate`)은 측정되지 않았다.

- 주인 판정: O 13, X 4
- 사람과 일치한 비율:

  | 판정 주체 | 일치 |
  |---|---|
  | 1차 Luna | 8/17 (47%) |
  | 2차 Sonnet | 9/17 (53%) |
  | tiebreak 후 최종 모델 라벨 | 15/17 (88%) |
  | 파이프라인(kept=O, dropped=X) | 14/17 (82%) |

- 파이프라인 세부:
  - kept 10건은 모두 O 였다. 갈린 건에서 날조가 통과한 사례는 없다.
  - dropped 7건 중 X 4건은 맞게 버렸고, O 3건은 과잉 drop 이었다.
- 최종 모델 라벨이 틀린 2건은 둘 다 "주인 O, 모델 X"였다. 모델 라벨은 사람보다 엄격한 쪽으로 틀렸다.
- 주인 라벨로 이 2건만 바꿔 다시 계산한 지표(`ownerCorrected`):
  - kept 정밀도: 150/150 그대로 (0.975~1.0)
  - 과잉 drop: 18/31 → 20/31 = 0.65 (0.47~0.79)
  - 2026-12-02 기준 주인은 "레이아웃이 나오면 본다" 고 했다. 감사 전까지 위 수치는 추정이다.

### 실험: chunk 검색 판정 `lecture-judge-chunk@1` (2026-12-03, **부분 결과**)

질문: 자막을 의미 단위 chunk(30~60 s, 10 s 겹침)로 묶어 문장마다 관련 chunk 를 검색해 판정자에게 주면, 인용 구간 ±30 s 만 보는 `lecture-judge@2` 보다 과잉 drop 이 줄어드는가. 원칙은 그대로다: 두 판정자 모두 supported + 근거 cue 범위가 유효한 인용(≤3 구간, 구간당 ≤90 s, 세그먼트 ±30 s 안)이어야 kept, 아니면 버림. 강의 밖 지식 금지.

```bash
uv run ingest lecture-chunkjudge --sheet $RAW/work/labels/l01-both --estimate
uv run ingest lecture-chunkjudge --sheet $RAW/work/labels/l01-both --max-calls 40 --audit-labels $RAW/work/labels/l01-both/audit/disputed17.md
uv run ingest lecture-chunkjudge --sheet ... --cached-only --audit-labels ...   # 호출 0, 두 판정자 답이 다 있는 문장만 (report-partial.json)
```

**완료 범위:** Gemini 개인 쿼터가 벤더 쪽에서 소진돼(429 "Individual quota reached", 리셋 약 2026-12-08 15시 KST) 끝까지 돌리지 못했다.

| | 두 판정자 답 있음 | 미실행 |
|---|---|---|
| CME295 L01 | 표본 90/90 + 심은 날조 7/7 | — |
| CS329Z L01 | 표본 26/91 + 심은 날조 2/9 | Gemini 65+7, Codex 30+3 (chunk 9호출 + 기준선 5호출) |

아래 수치는 두 판정자 답이 다 있는 **116문장 + 날조 9건**이다. 라벨은 모델 보조 라벨, `ownerCorrected` 는 주인 감사 17장 중 이 범위에 든 9장을 주인 라벨로 바꾼 것이다.

| 지표 | 기준선 `judge@2` | chunk `judge-chunk@1` |
|---|---|---|
| kept 정밀도 (모델 라벨) | 97/97 = 1.0 (0.96~1.0) | 97/98 = 0.99 (0.94~1.0) |
| kept 정밀도 (`ownerCorrected`) | 97/97 = 1.0 | 98/98 = 1.0 |
| 과잉 drop (`ownerCorrected`) | 11/19 = 0.58 (0.36~0.77) | 10/18 = 0.56 (0.34~0.75) |
| 심은 날조 통과 | 0/9 | 0/9 (9건 모두 두 판정자 unsupported) |
| 주인 감사 17장 중 범위 안 9장, 주인과 일치 | 8/9 | 9/9 |

- **상태가 바뀐 문장 9/116 (8%)**: 기준선 drop → chunk kept 5건(주인 라벨 기준 모두 O, 그중 3건은 근거가 인용 밖이라 재인용 `kept-recited`), 기준선 kept → chunk drop 4건(모두 O). **순효과는 O 1건 회복**이고 구간이 완전히 겹친다. 개선이라고 말할 근거가 없다.
  - 잃은 4건: `judge-partial` 1(AutoGPT 언급 chunk 가 검색에 안 잡힘), `judges-disagree` 2(한쪽이 용어 명칭·세부를 partial 로), `evidence-not-citable` 1(S108: 한 판정자가 c0034–c0063 처럼 90 s 넘는 근거를 줘서, 두 판정자 근거를 합친 인용이 무효가 됨. 다른 판정자 근거만으로는 유효했다).
  - 감사 9장 중 바뀐 것은 S076 하나(주인 O, 기준선 drop → chunk `kept-recited`).
- **검색:** 한국어 문장과 영어 자막이 공유하는 건 라틴 용어·숫자뿐이라, 어휘 검색이 한 개라도 chunk 를 찾은 문장은 37/125. 나머지는 인용 chunk + 이웃 chunk 로 채워진다. 즉 이 변형의 실체는 "검색" 보다 "창을 ±30 s 에서 인용 주변 최대 4 chunk(≈2~4분)로 넓힌 것"에 가깝다.
- **비용:** 호출 수는 기준선과 같은 구조(판정자당 14문장 1호출; 전체 실험 36호출 = chunk 30 + 기준선-날조 6). 프롬프트가 길어 Gemini(carbon) 1호출에 386~596 s, 600 s 타임아웃 2회. 이번 세션 성공 호출: Gemini 8, Codex 11(가중치 2 → 22점).

**한계**
- 표본의 64%(116/181), 날조 9/16 에서만 측정했다. CS329Z 는 26문장뿐이라 강의 간 차이는 말할 수 없다.
- 과잉 drop 분모가 18~19건이라 구간 폭이 ±0.2 다. 0.05 수준 차이는 이 표본으로 검출할 수 없다.
- 라벨은 모델 보조 라벨이고, 주인 감사는 갈린 17장 중 9장만 이 범위에 들었다.
- 판정자는 같은 두 계열(Gemini·Codex)이라 재판정 노이즈(같은 문장에 다른 판정)가 바뀐 9건에 섞여 있다. 같은 프롬프트 재실행 분산은 재지 않았다.

**권고:** chunk 판정을 기본 판정자로 채택하지 않는다. 정밀도는 지켰지만(날조 0 통과, kept O 100%) 과잉 drop 은 0.58 → 0.56 으로 움직이지 않았고, 회복분(5)만큼 잃었다(4). 과잉 drop 을 줄이는 데는 이미 측정된 J2 `lecture-repair`(43건 중 36건 회복)가 더 효과적이다. 남길 만한 것은 두 가지다.
1. **판정자별 근거 인용 검증**: `decide` 가 두 판정자의 근거를 합쳐 하나라도 90 s 를 넘으면 버리는데, 유효한 쪽 근거만 써도 원칙(인용 필수)은 지켜진다. S108 같은 손실이 사라진다. 다음 PR 후보.
2. **재인용(`kept-recited`)**: 인용이 틀린 O 문장 3건을 근거로 다시 묶어 살렸다. J2 에 "인용만 고치기" 경로로 넣는 것을 검토할 만하다.
- 나머지 72문장은 Gemini 리셋 후 `--max-calls 20` 로 이어 돌리면 캐시에서 재개된다(chunk 9 + 기준선 5 = 14호출). 위 권고가 바뀔 가능성은 낮다고 본다. 지금 결과의 방향(순효과 0)을 뒤집으려면 남은 65문장에서 회복이 손실보다 5건 이상 많아야 한다.
- **쿼터 관측:** `ai stat` 의 agy-gemini 자기규율 상한(5시간 60, 주간 500)은 실제 벤더 한도보다 크다. 5시간 28/60, 주간 165.9/500 에서 벤더가 "개인 쿼터 소진, 129시간 후 리셋"을 반환했다. `ai stat` 은 이를 "1시간 닫힘"으로만 표시해 재시도가 반복된다(이번에 429 9회, 과금 없음). ai-harness 정책의 agy-gemini 주간 상한 하향과 리셋 시각 표시가 필요하다.

## 교차 검수 `lecture-xreview@1` (P5, `study_pipeline/lecture/xreview.py`)

```sh
uv run ingest lecture-xreview --only <lid> --judged <run>/repaired.json --estimate
uv run ingest lecture-xreview --only <lid> --judged <run>/repaired.json --max-calls 1   # 종료 코드 3 = HIGH 있음
```

- **왜:** 문장 판정자는 문장마다 인용 ±30초만 본다. 이웃 문장과 합쳐 생기는 오해, 강의 다른 곳과의 모순, 절 전체의 일반론(2026-11-16 검수 HIGH 15건의 유형)은 못 본다.
- **방법:** 초안기와 다른 계열 1명(Sonnet 초안 → Codex sol high, Codex 초안 → Sonnet)이 kept 문장 전체를 **자막 전체**와 대조해 HIGH/MED/LOW 를 JSON 으로 낸다. 누락과 문체 취향은 보고하지 않는다. 회귀 라벨(`ddf2e2e.yaml`)에 그 강의의 HIGH 지적이 있으면 "다시 나오지 않았는지" 확인 목록으로 같이 준다.
- **입력 전달 버전 (2026-12-14):** 캐시 키에 `TRANSPORT = "stdin-utf8@1"` 이 들어간다. ai-harness `96aaf1a` 이전 `ai` 는 stdin 을 16KB 조각마다 따로 디코드해서, 16KB 를 넘는 xreview 프롬프트(92~140KB)의 경계에 걸린 한글이 U+FFFD 로 깨졌다(L01 검수자가 지적한 깨진 글자 2곳이 정확히 그 자리). 그때 받은 검수 결과는 디스크에 남지만 다시 쓰지 않는다. 판정(≤23KB, 16KB 뒤는 영어 자막뿐)과 초안은 영향이 없었다.
- **결과:** `work/<lid>/xreview/<key>.json` (문장 ID·심각도·한국어 이유, 자막 인용 없음). 고치지 않는다. HIGH 가 나오면 그 문장을 원장에서 버리거나 repair 로 다시 판정한다.
- **공개 회귀 기준:** xreview HIGH 0. 이것은 사람 검수(`review.by: human`, 스키마 강제) 전에 통과해야 하는 기계 기준이고, 공개(`reviewed`) 자체는 여전히 사람만 바꾼다.

## 기계 공개 게이트 `lecture-publish` (주인 결정 2026-12-10, `study_pipeline/lecture/publish.py`)

주인은 파이프라인 강의를 사람이 읽지 않고 기계 검수로 공개한다. 아래 게이트를 **모두** 통과한 강의만 `--apply` 가 `status: reviewed` 와 `review: {by: human, verdict: pass}` 를 쓰고, `reasons` 첫 줄에 "주인 위임 2026-12-10: 기계 검수(xreview HIGH 0) 통과를 주인 승인으로 갈음, 사람이 본문을 읽지 않음" 을 적는다. 통과 못 한 강의는 draft 로 남는다. 계약·스키마는 바꾸지 않았다.

```sh
uv run ingest lecture-xreview --only <lid> --judged <run>/repaired.json --max-calls 1
uv run ingest lecture-render  --only <lid> --judged <run>/repaired.json [--topics cs329z]
uv run ingest lecture-publish --only <lid> --judged <run>/repaired.json --estimate
uv run ingest lecture-publish --only <lid> --judged <run>/repaired.json --max-calls 2 --apply   # 종료 코드 3 = 게이트 실패
```

| 게이트 | 내용 | 실패 시 |
|---|---|---|
| G1 미판정 0 | 판정 대상 문장 중 `pending`·`judge-failed` 가 없다. 쿼터로 일부만 판정된 원장은 공개하지 않는다(fail closed) | 공개 안 함 |
| G2 xreview HIGH 0 | 이 원장 그대로의 교차 검수 결과가 있고 HIGH 가 0 | 공개 안 함 |
| G3 canary 전부 검출 | kept 문장에서 결정적으로 만든 틀린 문장(숫자 2배, 다른 챕터 영어 용어로 바꾸기, 서술어 부정) 최대 6개를 같은 판정자 2명에게 판정받아 전부 not kept. canary 는 work 보고서에만 있고 원장·화면에 들어가지 않는다. 판정 1배치 × 2 = 2회 | 공개 안 함 |
| G4 파일 = 원장 렌더 | 강의 파일이 원장의 재렌더와 같다 | 공개 안 함 |
| G5 숫자 경보 0 | kept 문장에 D5(인용 ±60초에 없는 숫자) 경보가 없다 | 공개 안 함 |
| 보고만 | 챕터별 kept 문장 수와 빈 챕터(누락은 문장 검사로 못 본다), D4 용어 경보, 자막 track(auto = ASR) | — |

보고서는 `RAW_DIR/work/<lid>/publish/<원장 sha12>.json` 이다.

### 기계 검수 체크리스트 대조 (주인 요청 2026-12-10)

| 항목 | 상태 | 비고 |
|---|---|---|
| 1 원자 주장 분해 + 문맥 붙인 주장 판정 | 부분 있음 | 원장 단위가 한 문장(D9: 한 문장·200자·`;` 없음)이고, 문맥 판정은 xreview(전체 kept 문장 × 자막 전체)가 한다. 문장을 다시 원자 주장으로 쪼개는 FActScore 식 분해는 넣지 않았다: 판정 호출이 2~3배가 되고 금요일까지 쿼터(codex 주간 잔량)가 병목이다 |
| 2 다른 계열 판정자 2명 일치 | 있음 | 결정 2, `ledger.validate` 가 계열 차이 강제 |
| 3 판정자 원문 인용 + 결정적 문자열 검사 | **넣음** | `lecture-judge@3`: `supported` 마다 4~20단어 인용, 발췌에 단어 그대로 없으면 `judge-quote-not-found` 로 drop |
| 4 전용 검증기(MiniCheck 류) 3번째 신호 | 안 넣음(기록) | 한국어 문장 × 영어 자막 교차 언어 검증 성능이 검증되지 않았고, 로컬 7B 모델 설치·보정이 금요일 범위 밖 |
| 5 판정자 보정(사람 감사 시트) | 있음(측정 완료) | §사람 감사 17장: 갈린 건에서 kept 10건 모두 주인 O(날조 통과 0), dropped 7건 중 3건 과잉 drop. kept 정밀도 150/150(0.975~1.0), 과잉 drop 0.65(`ownerCorrected`). @3 인용 검사는 drop 쪽으로만 움직여 정밀도를 낮추지 않는다 |
| 6 민감도 대조군(canary) | **넣음** | G3 |
| 7 누락 검사(챕터별 커버리지) | **넣음(보고)** | 공개 보고서·PR 표에 챕터별 kept 수와 빈 챕터 |
| 8 퀴즈 자기 검사 | 범위 밖 | 카드 워커 담당 |
| 순서·장황함 편향 | 해당 없음 | 비교 판정이 없다(문장별 절대 판정) |
| 패러프레이즈 관대함: 숫자·용어 결정적 대조 우선 | 있음 + **강화** | D4·D5 경보가 판정자에게 간다. G5 로 kept 숫자 경보가 있으면 공개하지 않는다. 부정어·인과 방향의 결정적 대조는 없다(한국어 부정 표현이 다양해 오탐이 크다). canary 의 부정 변형이 판정자 민감도를 대신 잰다 |
| ASR 오류 | 부분 | 자막 track(manual/auto)을 보고서에 남긴다. 슬라이드 텍스트가 없어 교차 확인은 못 한다 |
| 캐시 오염 | 있음 | 판정 캐시 키 = 프롬프트 ID·role·기대 backend/model·effort·문장·인용·자막 해시·발췌 해시. 다른 계열 답은 캐시에 있어도 다시 묻는다 |
| 부분 실행 fail closed | 있음 + **강화** | 문장 단위: `judge-failed` 는 렌더 안 됨. 강의 단위: G1 |
| 강의 밖 보충 금지, 판정자에 "자막에 없으면 unsupported" | 있음 | 결정 3, D11, 판정 프롬프트 |
| 공개 기록에 주인 위임·사람 미열람 명시 | **넣음** | `review.reasons` |

## 렌더 (`study_pipeline/lecture/render.py`, `ingest lecture-render`, PR 4)

```sh
uv run ingest lecture-render --only cs329z-2026au-l01 --judged ~/.cache/study-platform/raw/work/cs329z-2026au-l01/run/<key>/judged.json
```

- **입력:** 판정까지 끝난 원장과 AG 가 만든 강의 파일 뼈대다. 뼈대가 없으면 렌더하지 않는다(결정 ⑥).
  - 예외(2026-12-10): `--topics <topicId…>` 를 주면 videos 매니페스트(제목·영상·길이·YouTube 챕터)와 같은 출처의 기존 강의 파일(course·term)로 뼈대를 만든다(`render.shell`). 생성 문장은 없고, 모든 구간에 같은 topicIds 를 단다. AG 가 나중에 구간별 topicIds 를 다듬을 수 있다. YouTube 챕터가 없는 강의는 만들지 않는다.
- **출력:**
  - `content/lectures/<course>/<lid>.md`
  - `pipeline/manifests/claims/<lid>.json`: 원장에 kept 문장마다 인용 시각 `evidenceSec` 을 붙인 것. commit 하며, 자막 원문은 없다.
- **렌더 규칙 (`lecture-render@2`):** 강의 화면은 카드가 아니라 **교재식 읽기 본문**이다. 주인의 목적이 "1시간 강의 대신 10~15분 읽을거리"이기 때문이다(2026-12-02).
  - 절 제목: YouTube 챕터 제목(manifest)
  - 절 첫머리 요약(`summaryKo`): 챕터 요약 kept 문장을 순서대로 이은 것
  - 본문(`readingParagraphs`): 요점 kept 문장을 강의 시간순으로 정렬해 문단으로 묶는다.
    - 문단 하나는 최대 4문장이다. 앞 문장 근거와 45초 넘게 떨어지면 새 문단을 시작한다.
    - 문장마다 근거 구간 `fromSec`·`toSec` 을 남긴다. 화면에서 문장 끝 위첨자 시각을 누르면 영상이 그 구간으로 간다.
  - `generation`: `by: pipeline`, `claimsRef`, `transcriptSha256`, 초안기·판정자 모델, 프롬프트 버전
  - dropped·`judge-failed`·`pending` 문장은 렌더하지 않는다.
  - syllabus·`slideRange`·`slideUnits` 는 렌더하지 않는다. 앞의 둘은 출처 없는 메타이고, v2 파일의 날짜는 이전 검수에서 틀렸다고 지적된 값 그대로였다.
- **화면** (`components/lectures/lecture-reading-view.tsx`)
  - 데스크톱: 왼쪽에 본문, 오른쪽에 앱 헤더 아래로 고정된 영상과 목차("약 n분 읽기")가 있다. 목차는 스크롤 위치에 따라 지금 읽는 절을 표시한다.
  - 모바일: 영상 다음에 접는 목차와 본문이 온다. 아무것도 고정하지 않는다.
  - 문장 끝 위첨자 시각을 누르면 그 문장을 옅게 강조하고 영상을 근거 구간으로 옮긴다. 시각 버튼에는 스크린리더용 이름("근거 구간 …로 영상 이동")이 있다.
  - 절 끝에는 그 구간의 문항 링크("이 절로 연습하기")가 붙는다.
- **status:** 생성 내용이 바뀌면 `status: draft` 로 돌리고 기존 `review` 를 지운다. 내용이 같으면 status 와 review 를 유지한다. draft 강의의 생성 내용은 학습자 화면에서 숨겨진다(CONTRACT §5). 로컬에서 보려면 `STUDY_SHOW_DRAFT=1 npm run dev` 로 띄운다.
- **CI 대조:** `ingest check` 가 원장만으로 다시 렌더해 파일과 비교한다. 원장에 없는 문장, 손으로 고친 문장, 렌더러가 쓰지 않는 필드는 모두 오류다. 로컬 hook 에서는 원장 파일 전체에 12단어 복사 검사도 한다.
- **첫 렌더(2026-12-02):** 아래 두 파일은 계속 draft 이고, 사람 검수 전이다.
  - CME295 L01: kept 90문장 → 9절, 31문단, 5,741자(500자/분 기준 약 11분)
  - CS329Z L01: kept 87문장 → 14절, 25문단, 6,337자(약 13분)
  - 문체는 아직 전달체("화자는 ~라고 말한다")가 섞여 있다(CS329Z 7문장). 교재식 서술체로 다듬으려면 초안 프롬프트를 바꿔(`lecture-draft@2`) 다시 초안·판정해야 한다. 강의당 약 50회 호출이다.

## CONTRACT 변경 (PR 4 에서 반영한 것과 남은 것)

반영(이 PR, AG 승인 필요):
1. §1 소유권: `content/lectures/` 의 생성 필드는 파이프라인이 쓰고, 뼈대·UI 메타는 AG 가 쓴다(결정 ⑥). `pipeline/manifests/claims/` 를 추가했다.
2. schema `generation`: `by: pipeline`, `claimsRef`·`transcriptSha256`·`pipeline` 을 추가했다. `pipeline` 이면 `claimsRef` 가 필수다.
3. schema 검수: pipeline 생성물은 사람만 검수한다(계열 3개가 이미 관여했다).
4. §3 "보충(강의 밖)" 허용 문구를 삭제했다(결정 ③).
5. §4·schema: 구간에 `readingParagraphs`(문단 → 문장, 문장마다 근거 구간)를 추가했다. 카드(`SlideStudyUnit`) 계약은 바꾸지 않았다. 파이프라인은 카드를 만들지 않는다.
6. §3.1: 원장은 commit 하고, `RAW_DIR/work/` 는 commit 하지 않는다. `ingest check` 가 원장과 파일 일치를 검사한다.

남음:
- `review.verdict: pass` 의 추가 전제(교차 검수 xreview HIGH 0)는 xreview 단계가 생긴 뒤에 넣는다.
- syllabus 메타(`date`·`instructor`)의 출처 스냅샷(`m*`)은 메타 수집 단계와 함께 넣는다. 그때까지 파이프라인 강의에는 syllabus 가 없다.

## 알려진 한계

- **ai-harness 사용 위험(결정 4):**
  - 구독 CLI(Codex·Antigravity 등)를 자동 파이프라인에서 호출하는 것이 각 구독 약관에 맞는지 **확인하지 못했다**.
  - CLI 는 temperature 와 seed 를 고정할 수 없고, 버전이 바뀌면 모델도 조용히 바뀐다. 그래서 재현성이 낮다.
    - 완화: 판정 결과를 문장 단위로 캐시한다. 같은 입력은 다시 부르지 않는다.
    - 완화: 원장에 실제로 답한 모델과 callId 를 남긴다.
  - role 이 폴백하면 다른 계열이 답할 수 있다. 완화: 실제 backend/model 로 계열을 다시 판정하고, 기대한 계열이 아니면 `judge-failed` 로 둔다.
  - 모델 이름이 소리 없이 사라질 수 있다(2026-12-01 gemini-4-argon 사례). 완화: 호출 전에 `ai doctor` 를 실행하고, 실패하면 중단한다.
  - 비용 상한은 성공 호출 수 예산(`--max-calls`)이다. 실행 전에 견적을 출력하고, 넘으면 실행하지 않는다. 실패는 재시도 1회와 실패 상한으로 묶는다.
  - 호출이 느리다(실측 1회 약 3~4분). 강의 1편 전체(약 20구간)는 판정자 2명 × 20~40 배치라 수 시간이 걸린다.
- 자막 원문을 외부 모델에 보내는 것과 `summary_link` 라이선스의 관계는 법적 판단이라 미확인이다. 원장에는 원문을 넣지 않는다.
- D4·D5 는 한국어로만 쓴 반대 서술("과제 있음", "4대"가 아닌 문장의 의미)을 못 잡는다. 정밀도는 판정 단계가 만든다.
- 자막이 틀리면 근거도 틀린다. 자동 자막 3편은 `track` 으로 구분한다.
- 회귀 라벨은 필드 단위라서 strict 수치는 문장 단위 정밀도가 아니다. 문장 단위 측정은 사람 라벨(결정 5, PR 5)에서 한다.
