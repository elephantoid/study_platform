# CONTRACT

Claude Code(CC)와 Antigravity(AG)가 병렬로 작업하기 위한 계약이다. 콘텐츠 형식의 정본은 `content/schema.json` 이고, 이 문서는 소유권·흐름·API 타입을 정한다. 계약을 바꾸려면 PR 하나로 이 두 파일을 함께 고치고, 상대 쪽 승인을 받는다.

## 1. 디렉터리 소유권

소유자만 쓴다. 다른 쪽은 읽기만 한다. 공용 파일은 계약 변경 PR 로만 고친다.

| 경로 | 소유 | 내용 |
|---|---|---|
| `pipeline/` | CC | Python + uv 수집 스크립트 (`ingest`) |
| `db/` | CC | Drizzle 스키마, 마이그레이션, `content/` → DB 동기화 |
| `lib/srs/`, `lib/grader/` | CC | FSRS, 채점 |
| `server/`, `docs/API.md` | CC | §4 의 API 구현 (Rust, PR #7). 예전 `app/api/` route handler 계획을 대체 |
| `lib/content/`, `tests/parity/` | AG | UI 서버 전용 콘텐츠 로더. 모양은 `server/` 와 같고 패리티 테스트가 지킨다 (§4) |
| `content/questions/`, `content/notes/` | CC | 면접 문항·개념 노트 생성 |
| `content/lectures/` | AG + CC 파이프라인 | 뼈대(id·영상·구간 경계·`topicIds`·UI 메타)는 AG. 파이프라인 강의(`generation.by: pipeline`)는 렌더(`ingest lecture-render`)가 `segments[].summaryKo`·`readingParagraphs`(생성 콘텐츠)와 `generation` 을 쓰고, `segments[].title` 을 `pipeline/manifests/videos.json` 의 YouTube 챕터 제목(원본 메타, 생성 콘텐츠 아님: draft 에도 보인다)으로 덮어쓴다 (주인 결정 2026-12-01 ⑥). `syllabus` 는 비파이프라인 강의에서만 AG 뼈대다. 파이프라인 강의는 출처 검증 규약이 생길 때까지 `syllabus`·`slideRange` 를 쓰지 않는다(렌더가 빼고 읽기 화면도 그리지 않는다, 주인 결정 2026-12-02) |
| `pipeline/manifests/claims/` | CC | 강의 claims 원장. 렌더된 강의 파일의 근거이며 commit 한다 (자막 원문 없음) |
| `app/`, `components/`, `lib/demo/` | AG | 화면, UI 컴포넌트, 데모 세션 데이터 |
| `content/sources.yaml`, `content/topics.yaml` | 공용 | 계약 변경 PR 로만 고친다 |
| `content/schema.json`, `docs/CONTRACT.md` | 공용 | 계약 변경 PR 로만 고친다 |
| 비공개 오버레이 `STUDY_PRIVATE_CONTENT_DIR` (repo 밖) | CC (주인 비공개 저장소) | `Self-Owned` 카드·계산 spec (§3.4), `Third-Party-Private` 기출 카드 (§3.5). 공개 repo 에 넣지 않는다 |
| `docs/` (그 외) | CC | 계획 문서 정본 |

## 2. 브랜치·PR

- 기준 브랜치: `chore/contract-v2` (계약 v2). main 병합 후에는 main.
- CC: `feat/pipeline-cc` (worktree `../study_platform-cc`)
- AG: `feat/ui-ag` (worktree `../study_platform-ag`). `chore/contract-v2` 위로 rebase 한다. 공유 파일 충돌은 v2 쪽을 택한다.
- 병합은 사람이 한다. main 에 들어가는 PR 은 테스트가 GREEN 이어야 한다.

## 3. 콘텐츠 흐름과 교차 검수

```
생성(소유자) → status: draft → 상대 쪽 검수 → review.verdict 기록 → status: reviewed → 사람 PR 승인 → status: published
```

- 검수는 **생성한 쪽의 반대편**이 한다. CC 문항은 AG(Gemini)가, AG 강의 요약은 CC(Claude)가 본다.
- **NotebookLM 산출물**(강의 `slideUnits` 해설 등)은 AG가 돌려서 `content/lectures/`에 넣되 `generation.by: notebooklm`으로 기록한다. 파일 안의 카드마다 `slideUnits[].generatedBy`도 적는다. NotebookLM은 Gemini 계열이므로, 파일이나 카드 중 하나라도 AG·NotebookLM이 쓴 것이면 검수는 CC 또는 사람만 한다(스키마가 강제). 자막 12단어 연속 복사 검사는 frontmatter 전체에 적용되고, 로컬 hook 에서는 참조한 강의의 자막이 없으면 오류다(CI 에는 자막이 없어 건너뛴다). 슬라이드 문장 원문 복사는 기계로 못 잡으므로 검수 체크리스트로 본다.
- **강의 근거 검증 파이프라인 산출물** (`generation.by: pipeline`, `docs/LECTURE_PIPELINE.md`). 문장마다 자막 cue 를 인용하고, 결정적 검사와 초안기와 다른 계열 판정자 2명이 모두 `supported` 로 본 문장(`kept`)만 렌더한다. 파일의 생성 필드는 `generation.claimsRef` 원장을 다시 렌더한 결과와 정확히 같아야 하며 `ingest check` 가 CI 에서 대조한다(원장에 없는 문장 = 오류). 카드(`slideUnits`)가 아니라 교재식 읽기 본문(`segments[].readingParagraphs`: 문단 → 문장, 문장마다 근거 자막 구간 `fromSec`·`toSec`)으로 렌더한다(주인 2026-12-02: 1시간 강의 대신 10~15분 읽을거리). 출처 없는 메타(`syllabus`·`slideRange`)는 렌더하지 않는다(§1: 출처 검증 규약 전까지 파이프라인 강의는 `syllabus` 미사용). 생성 내용이 바뀌면 `status: draft` 로 돌아가고, 검수(`review`)는 사람만 한다(초안기·판정자가 이미 세 계열을 다 썼다. 스키마가 강제).
- **NotebookLM 입력과 슬라이드 출처** (2026-11-16 검수에서 두 강의가 fail 한 뒤 추가). 노트북에 넣은 소스를 `generation.sources[]` 에 적고, 강의 영상(`youtube`) 또는 자막(`transcript`)이 반드시 들어가야 한다(스키마). AG 파일 안의 NotebookLM 카드도 같다(`ingest check`). 슬라이드 번호(`slideRange`·`slideNumberLabel`)는 `syllabus.slidesUrl`(실제 PDF)의 쪽수로만 매기고 `deckPageCount` 를 넘으면 오류다. 덱이 없으면 슬라이드 필드를 모두 뺀다. `notebookLmUrl` 은 `…/notebook/<id>` 공유 URL 만 허용한다. 카드 시각이 전부 구간 시작과 같으면 경고한다. 이 규칙들은 지어내기를 어렵게 만들 뿐이며, 마지막 방어선은 자막 대조 검수다.
- 검수자는 frontmatter 의 `review` 만 쓴다. 본문은 고치지 않고 `reasons` 에 적는다. 수정은 소유자가 한다.
- `fail` 이면 소유자가 고친 뒤 `review` 를 지우고 다시 요청한다.
- `published` 전환은 사람만 한다.
- 스키마(`reviewGate`)가 기계적으로 막는 것: 검수 없는 `reviewed/published`, `fail` 판정의 승격, 생성자 본인의 검수(`generation.by == review.by`). 도구는 계열이 아니므로(antigravity 는 Gemini 와 Claude 를 함께 낸다) `ingest check` 가 `generation.model`·`review.model` 이름으로 **모델 계열**(openai `gpt-`·`codex` / anthropic `claude-` / google `gemini-`·`notebooklm`)을 비교해 같은 계열 검수를 오류로 막는다. Codex 가 만든 것은 `by: codex`(모델은 OpenAI 이름이어야 한다)로 적고 Codex 는 그것을 검수할 수 없다(2026-12-10). mcq 는 해설의 `정답: ③` 이 `answerIndex` 와 같아야 한다(`ingest check`).
- **기계 교차 검수로 reviewed** (주인 위임 2026-12-10, 강의 `lecture-publish` 와 같은 원칙): 생성 계열과 다른 계열이 자막 구간과 대조해 pass 한 카드는 `status: reviewed` 로 둔다. `review.reasons` 첫 줄에 "주인 위임 2026-12-10: 기계 교차 검수 통과를 주인 승인으로 갈음, 사람이 본문을 읽지 않음" 을 적고, 검증 계열과 근거(대조한 구간·결정적 검사)를 이어 적는다. `published` 는 여전히 사람만 바꾼다. 스키마로 막을 수 없는 "published 는 사람이 바꿨는가"는 `ingest gate` 가 검사한다.
  - 로컬: `.githooks/pre-commit` (`git config core.hooksPath .githooks`, 모든 worktree 공유) 이 테스트, `ingest check --require-transcripts`, `ingest gate` 를 돌린다. published 전환이 있으면 터미널(`/dev/tty`)에서 `publish` 를 입력해야 커밋된다. 에이전트 셸에는 터미널이 없어 거부된다.
  - GitHub: `.github/workflows/content.yml`. published 전환이 있는 PR 은 `publish-approved` 라벨이 없으면 실패한다.
  - 한계: `--no-verify` 나 라벨 직접 부착은 막지 못한다. 최종 관문은 사람의 병합이다. 이 장치는 전환을 눈에 띄게 만들 뿐이다.
- 라이선스는 닫힌 목록이다. `verbatim` 은 허용 목록(`verbatimLicense`)의 라이선스만 쓸 수 있다 (fail closed).
- 검수 체크리스트: 사실 오류 / 강의에서 말하지 않은 일반 지식이 섞였는가 ("보충(강의 밖)" 표기도 허용하지 않는다, 주인 결정 2026-12-01 ③) / 슬라이드 번호가 실제 덱과 맞는가 / `reviewTarget`·`segmentId` 가 실재하는가 / 타임스탬프가 영상 길이 안에 있는가 / 자막 원문이 섞였는가 / 슬라이드 문장이 그대로 옮겨졌는가 / `link_only` 소스 원문이 섞였는가 / 기존 문항과 중복되는가.
- `followUps`(꼬리질문)는 선택 항목이며, 넣을 때는 정확히 3개다. 생성은 CC 문항 생성기가 한다. 개념 카드(`concept`)에도 둘 수 있다 (근거: PR #3 이 concept 11개에 붙였고 PR #7 API 가 그대로 내보낸다). 개념 카드의 꼬리질문은 해설을 펼친 뒤 채점 없는 자가 점검으로만 연다. 퀴즈 카드의 꼬리질문은 본 문항을 제출한 뒤 연다. 어느 쪽이든 `rubricKeywords`·`modelAnswerKo` 는 그 꼬리질문 답을 확정하기 전에는 화면에 보이지 않는다.
- **문항 숨김 `hidden`** (주인 결정 2026-12-02). `hidden: {reason, decidedBy: human, date}` 가 있는 문항은 학습자에게 보이지 않는다. 서버는 검증만 하고 메모리에 올리지 않으며(목록·단건 404·복습 큐·통계·토픽 `cardCounts` 모두에서 빠진다), `lib/content` 로더도 같이 뺀다(`tests/parity/` 가 대조). 파일은 지우지 않고 사유를 남긴다. **로더 규칙**: 두 로더 모두 hidden 카드도 스키마·참조·중복 id·출처 등 모든 검사를 거친 **검증 집합**에 넣고, 마지막 노출 단계에서만 뺀다(검사 순서로 우회 불가). 카드끼리 가리키는 검사(예: 다른 카드를 복습 대상으로 지정)는 존재 확인을 검증 집합으로 하고, 노출 카드가 hidden 카드를 가리키면 오류다. 비공개 오버레이 등 다른 출처의 카드도 같은 두 집합 규칙을 따른다. 추출 카드의 사유(`reason`) 정본은 `pipeline/overrides/*.yaml` 이고 카드 파일은 그 결과다. 추출하지 않는 카드(eip-original·interview-original·강의 문항 등)는 override 를 둘 수 없으므로(`overrides.py` 가 거부) 카드 frontmatter 가 정본이다(`pipeline/tests/test_hidden.py` 가 추출 카드의 일치와, 모든 숨김 카드에 대해 '사유가 가리키는 카드는 숨김이 아님'을 검사). 결정은 사람만 하며(스키마가 `decidedBy: human` 으로 강제), 추출 카드는 `pipeline/overrides/*.yaml` 의 `hidden` 으로 넣어 재추출에도 남게 한다. 추출 카드의 교차 검수 기록도 같은 이유로 `pipeline/overrides/*.yaml` 의 `review` 로 넣는다(카드 frontmatter 로 복사되고 둘이 같은지 `pipeline/tests/test_hidden.py` 가 검사). 되돌리려면 필드를 지운다. `status`(검수 단계)와는 별개다.
- `syllabus`·`slideRange`·`slideUnits`는 선택 항목이다. 강의계획서·슬라이드가 없는 재생목록(IBM)은 생략한다.

## 3.2 시험 트랙 (eip, 정보처리기사 필기)

주인 결정 2026-12-02 (트랙은 `roleId: eip`, 필기만, 자체 제작 콘텐츠는 CC-BY-4.0). 근거와 설계는 `docs/EIP_RESEARCH.md`.

- **콘텐츠 소스**: `sources.yaml` 의 `eip-original` (`kind: original`, `reuse: verbatim`, `license: CC-BY-4.0`) 하나다. 국가기술자격 시험문제는 한국산업인력공단 저작물이고 공공누리 대상이 아니다. **기출 원문, 기억 복원 문제, 외부 사이트 문항·해설은 공개 content/ 에 넣지 않는다**(비공개 오버레이 수록은 §3.5). 프롬프트에 외부 문항을 넣고 "변형"하는 것도 금지한다. 카드는 출제기준 세세항목과 표준 지식으로 새로 쓴다. `kind: original` 의 `attribution` 은 "실제 기출 아님" 을 포함해야 한다(스키마). 그러면 출처 배지(§5)에 그대로 나온다.
- **토픽**: `eip-written`(시험) → 과목 4개(과락 단위) → 주요항목 20개. 카드의 `topicId` 는 주요항목이다. 트리의 정본은 `pipeline/manifests/exams/eip-w-2027.json` 이다. 항목 **명칭만** 담았고, 공단 원문(HWP)과 대조하기 전이다(`verifiedAgainstOriginal: false`, 주인 확인 필요).
- **시험 구조(examSpec)**: 시험 트랙마다 `pipeline/manifests/exams/<examStandard>.json` 의 `examSpec` 이 정본이다(주인 결정 2026-12-02, AG 추천): 트랙 roleId, 루트 토픽, 과목 수, 과목당 문항 수, 시간, 과락 비율, 합격 평균 비율, 보기 수. 스키마 `$defs/examSpec` 이 형식을 정하고, 검사기·서버 로더·웹(대시보드·모의고사)이 여기서 읽는다. 새 시험은 manifest(`exams/<examStandard>.json`, 파일 이름 = `standard`)와 스키마 열거값(`$defs/examStandard`, 새 트랙이면 `$defs/examTrack`·`$defs/roleId` 도), 새 트랙이면 서버 `RoleId`·웹 `ROLE_IDS`·`ROLE_NAMES`(`EXAM_TRACKS` 는 examSpec 트랙만)와 `topics.yaml` 루트 토픽을 함께 추가한다. 한 트랙의 manifest 들은 같은 `rootTopic` 을 써야 하고, 읽을 수 없거나 형식이 틀린 manifest 는 검사기·서버 모두 오류다(fail closed). 구조가 examSpec 에 맞지 않는 시험(과목별 문항 수가 다르거나 부별 합격 기준이 있는 cim·cca)은 `examSpec` 대신 그 트랙 부분만 담은 `trackSpec`(track·rootTopic·name·choiceCount, `$defs/trackSpec`)을 둔다. manifest 는 둘 중 하나만 갖는다. `trackSpec` 시험은 카드 검사(트랙·루트 토픽·보기 수·세세항목)는 같고 모의고사·시험 대시보드는 없다(웹 `EXAM_TRACKS` 는 examSpec 트랙만). 서버·웹 이미지는 `pipeline/manifests/exams/` 를 함께 싣는다.
- **카드 규칙** (스키마 + `ingest check`, 서버 로더도 같은 결과를 낸다):
  - 트랙 roleId(`examTrack`) 하나만 쓴다(면접 직무와 섞지 않는다). `roles` 에 트랙이 있는 것과 토픽이 그 트랙 `examSpec.rootTopic` 아래인 것은 함께 간다.
  - `type` 은 `concept` 또는 `mcq` 다. mcq 는 보기 정확히 `examSpec.choiceCount`(eip 는 4)개와 `answerIndex` 를 가진다.
  - `examStandards`(예: `[eip-w-2027]`)와 `syllabusRefs`(세세항목 번호 `과목.주요항목.세부항목.세세항목`, 예: `2.2.2.4`)는 필수다. 번호는 manifest 에 있어야 한다. 번호가 카드 토픽과 다른 주요항목이면 경고한다. 시험 트랙(`examTrack`)이 아닌 카드는 두 필드를 쓰지 않는다.
  - mcq 는 `reviewTarget.cardId`(다른 `concept` 카드)가 필수다. 오답 뒤에 그 개념 카드로 보낸다. 시험 트랙 concept 카드는 `reviewTarget` 을 생략할 수 있다(주인 결정 2026-12-02, AG 추천).
  - `followUps`(꼬리질문)는 쓰지 않는다. 4지선다 재인 시험이라 같은 세세항목의 mcq 여러 개가 그 역할을 한다.
- **mcq 해설**: 모든 mcq 는 `## 해설`(보기별 정오 이유)이 필수다. 해설과 `answerIndex` 는 **답 제출 전 응답에 싣지 않는다.** 채점 응답(`POST /api/attempts`, mcq 는 결정적 채점)으로만 준다.
- **출제기준 필터**: 카드 목록과 복습 큐는 `standard=<a>[,<b>…]` 로 거른다(주인 결정 2026-12-02, AG 추천). 목록 중 하나라도 `examStandards` 로 가진 카드만 남고 면접 카드는 빠진다. 복습 큐는 `role` 로도 거른다(`role=eip`). 구기준 전용 카드는 만들지 않는다. 2026 이하 기준에서 신기준으로의 매핑은 `docs/EIP_RESEARCH.md` §2.3 에 있다.
- 검수는 기존 §3 흐름 그대로다. 체크리스트에 "정답이 하나뿐인가(복수 정답·정답 없음)", "특정 기출과 지문이 같은가" 를 추가한다.

## 3.3 자체 제작 면접 카드 (interview-original)

주인 결정 2026-12-07. 레포·강의 소스로 메울 수 없는 면접 공백(ML 시스템 디자인, LLM 응용 등, `docs/MLE_RESEARCH.md`)은 CC 가 직접 쓴다. `sourceId: interview-original`(`kind: original`, CC-BY-4.0) 하나를 직무(mle·rs·agent·ds) 공통으로 쓴다. 공개 면접 가이드·후기는 주제 범위 판단에만 쓰고, 문항·해설 원문과 그 "변형"은 넣지 않는다. 흐름·검수·꼬리질문 규칙은 §3 그대로다(검수는 다른 계열).

## 3.4 시험 트랙 (cim 투자자산운용사, cca 신용분석사)

주인 결정 2026-12-02: 두 시험 모두 첫 회차 전 범위, 자체 작성 콘텐츠는 `Self-Owned`(비공개, 재배포 안 함), **공개 repo 에 올리지 않는다**. 근거와 설계는 `docs/EXAMS_FINANCE.md`. §3.2(eip)의 카드 규칙(트랙 단독 `roles`, `concept`·`mcq` 만, `examStandards`·`syllabusRefs`·`reviewTarget.cardId` 필수, 꼬리질문 없음, mcq `## 해설` 은 제출 뒤에만)을 그대로 따르고, 아래만 다르다.

- **보관 위치**: 카드(`questions/<topicId>/*.md`)와 계산 spec(`calc/<cardId>.yaml`)은 비공개 오버레이 `STUDY_PRIVATE_CONTENT_DIR`(기본 `~/.local/share/study-platform/private`, repo 밖)에만 둔다. 공개 repo 에는 schema·출처 메타(`cim-original`·`cca-original`)·토픽 트리·범위 manifest·코드만 있다. `ingest check`·서버·`lib/content/load.ts` 가 같은 규칙으로 읽고, 오버레이 카드는 `Self-Owned` 출처만, 공개 카드는 `Self-Owned` 출처 금지다(오버레이 PR). `cim`·`cca` 카드는 각각 `cim-original`·`cca-original` 만 인용하므로(스키마) 공개 `content/` 에 들어올 수 없다. 공개 카드의 `reviewTarget.cardId` 는 오버레이 카드를 가리킬 수 없다(오버레이가 없는 곳에서 대상이 사라진다). manifest `volatile` 범위의 `basis`·`asOf` 필수 규칙은 서버 로더도 같이 검사한다. 오버레이가 없으면 공개 콘텐츠만으로 동작한다.
- **출처**: `license: Self-Owned` 는 `kind: original` 에만 쓴다(스키마). 기출·복원 기출·교재 문장·교재 요약은 넣지 않는다. 교재는 범위 확인(목차 수준)에만 쓴다.
- **토픽·범위**: `cim`(과목 3, 세부과목 16) · `cca`(과목 4, 세부 7). 정본은 `pipeline/manifests/exams/cim-2026.json`·`cca-2027.json`(`trackSpec`, §3.2). 공식 원문은 과목·세부과목·문항 수(투운사)/배점(신용분석사)뿐이고, 단원 이하는 study_platform 이 나눈 학습 단위다(`verifiedAgainstOriginal: false`).
- **보기 수**: `trackSpec.choiceCount` — `cca` mcq 5개(공식), `cim` mcq 4개(공식 미확인, 확인되면 manifest 변경).
- **기준일**: manifest 의 `volatile` 세부과목(투운사 세제·금융상품·부동산상품·자본시장법규·협회규정, 신용분석사 회계 3개) 카드는 `basis`(1차 근거: 법령 조문·기준서·산식)와 `asOf`(확인일)가 필수다(`ingest check`). 트랙 밖 카드는 `basis`·`asOf`·`calc` 를 쓰지 않는다.
- **계산 문제**: 투운사·신용분석사 mcq 는 `calc`(true/false)를 명시한다. `true` 면 오버레이 `calc/<cardId>.yaml` 이 정답을 다시 계산해야 한다(`ingest calc-verify`, 코드 실행 없는 산식 평가).
- 검수는 §3 흐름 그대로다(`status: draft`, 다른 계열 + 사람). 검수자도 비공개 디렉터리를 공개 위치로 옮기지 않는다.

## 3.5 기출 문항 (past-exam, 비공개 오버레이 전용)

주인 결정 2026-12-17: 공단 공개 원문과 시중 복원 기출을 **원문 그대로** 수록하되, 공개 repo 에는 넣지 않는다. 시험 트랙 공통 규칙이다(eip 가 처음, SKCT 등 다른 시험도 같은 규칙). 근거(저작권·공공누리 범위)는 `docs/EIP_RESEARCH.md` §8.

- **위치**: 카드는 비공개 오버레이 `STUDY_PRIVATE_CONTENT_DIR`(기본 `~/.local/share/study-platform/private`, 주인 비공개 저장소 `study-platform-private`)의 `questions/<topicId>/` 에만 둔다. 그 저장소도 작업 브랜치·PR 로만 바꾸고 병합은 주인 허락 후다. 공개 repo 에는 schema·출처 메타·로더 코드·합성 테스트만 있다.
- **출처**: `sources.yaml` 에 시험별 출처 하나(`kind: past-exam`, `license: Third-Party-Private`, `reuse: verbatim`)를 둔다. eip 는 `eip-past`. 스키마가 `past-exam` ⇔ `Third-Party-Private` 를 묶는다. `Third-Party-Private` 는 `Self-Owned` 와 함께 **비공개 라이선스**(`PRIVATE_LICENSES`)다: 오버레이 카드는 둘 중 하나만, 공개 카드는 둘 다 금지(`ingest check`·서버·웹 로더 같은 규칙).
- **문항별 출처(`pastExam`, 필수)**: `round`(회차, 예 `2022-1`), `number`(원 문항 번호), `originalSubject`(출처의 과목명, 구 출제기준이면 구 과목), `origin`(`official` 공단 공개 원문 / `recalled` 수험생 복원), `refs[]`(확인한 책·사이트마다 `name`·`url`·`retrievedAt`·그 출처의 정답 `answerIndex`). 출처 `past-exam` 카드와 `pastExam` 은 함께 간다. `pastExam` 은 시험 트랙 mcq 에만 쓴다(스키마).
- **정답이 갈릴 때**: `refs[].answerIndex` 가 서로 다르거나 카드 `answerIndex` 와 다르면 `resolution`(교차 검수로 확정한 근거)이 필수다(`ingest check`·서버 로더). `pastExam` 은 API 응답에 싣지 않는다(출처별 정답이 들어 있다).
- **원문과 해설**: `## 문제` 지문과 `choices` 는 출처 원문 그대로 옮긴다(오탈자만 고치고 고친 것은 `resolution` 이나 해설에 적는다). 출처의 해설 문장은 옮기지 않고 `## 해설` 은 새로 쓴다(싼 모델 초안 → 다른 계열 교차 검수).
- **출제기준 매핑**: 카드의 `topicId`·`syllabusRefs`·`examStandards` 는 **현행 출제기준**(eip 는 `eip-w-2027`)을 따른다. 판단은 문제 내용(세세항목)으로 하고 출처 과목 번호로 하지 않는다(`EIP_RESEARCH.md` §2.3). 현행 기준에서 삭제된 범위의 문제는 수록하지 않고, 오버레이 저장소의 제외 목록에 회차·번호·사유만 남긴다.
- 유료 서비스 로그인이나 접근 제한은 우회하지 않는다. 공개로 열람 가능한 출처만 쓴다.

## 3.1 ID·본문 규칙

- **강의 ID** `<sourceId>-l<NN>`, **구간 ID** `<lectureId>-s<NN>`. 둘 다 `pipeline/manifests/videos.json` 이 정본이다. AG 는 강의 파일을 만들 때 manifest 의 `lectureId` 와 `segments[].id/startSec/endSec` 를 그대로 쓴다.
  - 강의 번호는 제목의 `Lecture N` / `Part N` 을 따르고, 없으면 다음 빈 번호를 쓴다. **한 번 부여한 번호는 바꾸지 않는다** (`lectureIds` 맵에 고정). 재생목록 순서는 강의 순서가 아니다 (CS329Z 는 6강이 맨 앞이다).
  - YouTube 챕터가 있는 강의(54/62편)는 챕터 = 구간이다. 챕터가 없는 강의(CS329A 등)는 AG 가 구간을 나누고 `s01` 부터 번호를 매긴 뒤 manifest 반영 PR 을 CC 에 요청한다. 분할은 `pipeline/overrides/segments.yaml`(강의별 `{startSec, title}` 오름차순 목록, 끝 = 다음 구간 시작·마지막은 영상 길이)에 둔다. `ingest scan`·`ingest transcripts`·`lecture-pack` 이 같은 함수(`study_pipeline/segments.py` 의 `segments_for`)로 구간을 얻으므로 manifest·raw 자막·근거 팩이 같은 구간 ID 를 갖는다. YouTube 챕터가 있으면 챕터가 우선하고, 분할 파일과 manifest 의 일치는 `tests/test_segments.py` 가 검사한다.
  - CC 는 아직 강의 파일이 없는 구간 ID 를 문항의 `reviewTarget.segmentId` 로 참조할 수 있다. `ingest check` 는 manifest 에 있으면 통과시키고 경고만 남긴다.
- **문항 본문**: `## 문제` 로 시작한다. `concept` 은 `## 해설` 이 필수다. `open` 의 모범답안은 `rubric.modelAnswerKo` 에 둔다.
- **개념 카드와 퀴즈 카드**: `type` 으로만 가른다. `concept` = 개념 카드(문제 + 해설). 채점하지 않으며 해설(`explanationMd`)을 펼친 뒤 FSRS 1–4 자가 평가만 한다. `open`·`mcq` = 퀴즈 카드(답을 내고 채점받는 카드). API 의 `type=quiz` 가 둘을 묶는다 (PR #7 `docs/API.md`). 채점(`POST /api/attempts`)은 mcq 만 있다(결정적). open 채점이 없는 동안 UI 는 점수를 만들지 않고, draft 문항은 GRADER R2 대로 제출 뒤 모범답안만 보여 준다.
- **원본 자막 위치**: `~/.cache/study-platform/raw/yt/<lectureId>.json` (전체 cue) 과 `<lectureId>.md` (챕터별 30초 단위 압축본, LLM 입력용). `ingest transcripts` 가 만든다. 두 worktree 가 같은 경로를 공유하며, 어떤 경우에도 repo 에 commit 하지 않는다. `STUDY_RAW_DIR` 로 경로를 바꿀 수 있다.
- **검증**: `cd pipeline && uv run ingest check`. 스키마, 참조 무결성(topic, source, note, segment), link_only 본문 길이, 구간 시각 범위, 파이프라인 강의 파일과 claims 원장의 일치(원장 스키마·판정 규칙 포함)를 검사한다. 0 errors 가 PR 조건이다.
- **claims 원장**: `pipeline/manifests/claims/<lectureId>.json` 은 commit 한다. 한국어 문장·cue ID·인용 시각(초)·판정 결과만 있고 자막 원문은 없다(로컬 hook 이 12단어 복사를 검사). 자막·근거 팩·캐시·라벨 시트가 있는 `RAW_DIR/work/` 는 commit 하지 않는다.

## 4. 앱 API 타입

정본 구현은 Rust 서버 `server/` 이고 엔드포인트·필드는 `docs/API.md` 가 자세히 적는다 (PR #7). 문항 경로는 **`GET /api/cards/{id}`·`GET /api/cards`** 로 통일한다 (예전 `/api/questions/:id` 는 쓰지 않는다). 서버에 아직 없는 엔드포인트(대시보드·강의·채점, API.md §6)는 아래 타입이 정본이다. 복습은 서버에 구현됐고(API.md §4) 아래 타입은 그 응답의 요약이다. UI 는 서버를 호출하기 전까지 `lib/content/load.ts`(서버 전용)가 같은 모양을 `content/` 에서 만들고, `tests/parity/` 가 실제 서버 응답과 필드 단위로 비교한다 (CI `web` 의 `parity` job).

```ts
type RoleId = "mle" | "rs" | "agent" | "ds" | "eip" | "cim" | "cca";   // 시험 트랙: eip 정보처리기사 필기 (§3.2), cim 투자자산운용사·cca 신용분석사 (§3.4)
type ContentStatus = "draft" | "reviewed" | "published";

type Attribution = { sourceId: string; license: string; reuse: "verbatim" | "summary_link" | "link_only"; attribution: string; url: string };

// GET /api/topics → { items: Topic[] }
type Topic = {
  id: string; name: string; parentId?: string;
  roles: Partial<Record<RoleId, number>>;   // topics.yaml 직무 가중치 1–3 (3 = 핵심)
  cardCounts: { concept: number; quiz: number }; // 그 토픽과 모든 하위 토픽
};

// GET /api/roles/:roleId/dashboard   (서버 미구현. 숙련도 masteredRatio 는 사용자 상태 API 와 함께 정한다)
type Dashboard = {
  role: { id: RoleId; name: string };
  dueCount: number;                         // 오늘 복습할 카드 수 (GET /api/review/stats 의 dueNow)
  topics: {                                 // 직무 가중치가 있는 하위 토픽, 가중치 내림차순
    id: string; name: string;
    weight: number;                         // 1–3. % 가 아니다
    cardCounts: { concept: number; quiz: number };
    sources: Attribution[];                 // 그 토픽 카드들의 실제 출처 (url = 출처 URL). 토픽 카드의 출처 배지
  }[];
  lectures: {
    id: string; course: string; term: string; title: string; durationSec: number; status: ContentStatus;
    attribution: Attribution;               // 강의 카드의 출처 배지 (url = YouTube 영상)
  }[];
};

type FollowUpItem = {
  id: string;                               // <cardId>-f<order>
  order: 1 | 2 | 3;
  promptMd: string;
  hintKo: string;
  rubricKeywords: string[];                 // 의미 일치로 채점. 문자열 포함 검사 아님
  modelAnswerKo: string;
  sampleFeedbackKo?: string;
  maxScore: number;
};

// GET /api/cards?type=concept|quiz|open|mcq&topic&source&difficulty&role&status&limit&offset
//   → { items: CardSummary[]; total: number; limit: number; offset: number }   (id 오름차순)
type CardSummary = {
  id: string; type: "concept" | "open" | "mcq"; topicId: string; sourceId: string;
  difficulty: "basic" | "intermediate" | "advanced"; roles: RoleId[]; status: ContentStatus;
  promptMd: string; hasFollowUps: boolean;
};

// GET /api/cards/{id}   (예전 QuestionView 의 상위 집합. rubric 은 서버에만 둔다)
type CardView = {
  id: string; topicId: string; sourceId: string; type: "concept" | "open" | "mcq";
  difficulty: "basic" | "intermediate" | "advanced"; roles: RoleId[]; status: ContentStatus;
  promptMd: string;                         // 본문 `## 문제` 구간
  explanationMd?: string;                   // concept 만. `## 해설` 이후 전부. mcq 해설은 채점 응답으로만 (§3.2)
  choices?: string[];                       // mcq 만. answerIndex 는 내보내지 않는다
  modelAnswerKo?: string;                   // open 만. UI 는 제출 전에는 화면에 보이지 않는다
  reviewTarget: { noteId?: string; segment?: { id: string; lectureId: string; videoId: string; startSec: number }; cardId?: string }; // cardId: 오답 시 볼 개념 카드 (eip)
  attribution: Attribution;                 // url: 노트 canonicalUrl → 강의 구간(watch?v=…&t=…s) → 출처 URL
  followUps?: [FollowUpItem, FollowUpItem, FollowUpItem]; // order 1→3. concept·quiz 모두 가능 (§3)
};

// POST /api/attempts  body: { questionId: string; answer: string | number }   (mcq 만 구현: answer = 보기 인덱스. open 은 503 GRADER_UNAVAILABLE)
type GradeResult = {
  questionId: string;
  score: number; maxScore: number;
  verdict: "pass" | "partial" | "fail";
  criteria: { id: string; desc: string; awarded: number; points: number; evidence: string }[];   // open 만
  deductions: { desc: string; points: number }[];
  feedbackKo: string;
  modelAnswerKo?: string;
  nextDue?: string;                         // RFC 3339, FSRS 결과
  // mcq 만 (결정적 채점, score 0|1 / maxScore 1). 아래 둘은 카드 응답에 없고 여기서만 나온다 (§3.2)
  correct?: boolean; chosenIndex?: number; correctIndex?: number;
  explanationMd?: string;                   // mcq 의 `## 해설`
  suggestedRating?: 1 | 3;                  // 오답 1(Again, UI 가 고정) / 정답 3(Good, 2·4 로 바꿀 수 있다)
};

// 복습 (FSRS, 단일 사용자 — 로그인 없음, 주인 결정 2026-12-01). 상세·오류·통계는 API.md §4
type ReviewState = "new" | "learning" | "review" | "relearning";

// GET /api/review/queue?limit=20&newLimit&type&topic   due 먼저(due 오름차순), 그다음 새 카드(id 오름차순)
type ReviewQueue = {
  items: { questionId: string; type: "concept" | "open" | "mcq"; topicId: string; status: ContentStatus;
           state: ReviewState; due: string | null }[];   // due: RFC 3339, 새 카드는 null
  dueCount: number; newCount: number; laterToday: number; newLimit: number; day: string;
};

// POST /api/review/{questionId}  body: { rating: 1 | 2 | 3 | 4 }   (FSRS Again/Hard/Good/Easy)
type ReviewResult = { questionId: string; rating: 1 | 2 | 3 | 4; state: ReviewState; nextDue: string;
  scheduledDays: number; stability: number; difficulty: number; reps: number; lapses: number; lastReview: string };

// GET /api/review/{questionId} → 상태 + logs(최근 50), GET /api/review/stats → 오늘 평가 수·남은 수 (API.md §4)

type SlideStudyUnit = {
  slideId: string;
  slideNumberLabel: string;                 // 예: "Slides 01–04"
  slideTitle: string;
  timestampSec: number;
  slideVisualBullets: string[];             // 슬라이드 요점을 한국어로 재구성. 원문 복사 금지
  explanationArticleMd: string;             // 해설 글 (NotebookLM 생성 가능)
  keyTakeawayKo: string;
  notebookLmPrompt: string;                 // NotebookLM 심화 질문 프롬프트
  generatedBy: "antigravity" | "notebooklm" | "human"; // 카드별 생성자 (frontmatter slideUnits[].generatedBy). UI 출처 표기와 교차 검수에 쓴다
};

// 파이프라인 강의(generation.by: pipeline)의 구간 본문. 원장 kept 문장의 렌더이며 손으로 고칠 수 없다 (ingest check)
type ReadingSentence = { textKo: string; fromSec: number; toSec: number }; // 근거 자막 구간(초)
type ReadingParagraph = { sentences: ReadingSentence[] };

type LectureSyllabus = {
  lectureNo: number;
  date: string;
  instructor: string;
  syllabusUrl: string;
  slidesTitle?: string;                     // 아래 셋은 실제 덱 PDF 가 있을 때만, 함께 있다
  slidesUrl?: string;                       // .pdf
  deckPageCount?: number;
  notebookLmUrl?: string;                   // 공유된 강의 전용 NotebookLM URL (…/notebook/<id>)
  readingLinks: { title: string; url: string }[];
};

// 생성 콘텐츠(summaryKo, slideRange, slideUnits, readingParagraphs, syllabus)는 draft 면 응답에서 빠진다 (§5). 화면에서 가리는 것이 아니다
type LectureSegmentView = {
  id: string; startSec: number; endSec: number; title: string; // title = YouTube 챕터 제목
  summaryKo?: string;                       // 구간 학습 가이드
  slideRange?: string;                      // 예: "Slides 1–11"
  slideUnits?: SlideStudyUnit[];            // 하나씩 넘기며 읽는 [슬라이드 + 해설 글] 카드
  readingParagraphs?: ReadingParagraph[];   // 파이프라인 강의: 교재식 읽기 본문 (draft 면 서버가 뺀다)
  questions: { id: string; type: "concept" | "open" | "mcq" }[]; // reviewTarget.segmentId 가 이 구간인 카드, id 오름차순
};

// GET /api/lectures/:id   (서버 미구현. 강의 전체 요약 summaryMd 없음)
type LectureView = {
  id: string; sourceId: string; course: string; term: string; title: string; videoId: string; durationSec: number;
  status: ContentStatus;
  generatedContentShown: boolean;           // false 면 위 생성 콘텐츠가 빠진 응답이다
  syllabus?: LectureSyllabus;               // IBM 등 강의계획서가 없는 재생목록, 또는 draft 면 없음
  segments: LectureSegmentView[];
  attribution: Attribution;                 // url = YouTube 영상
};
```

모의 면접(`MockInterview`, `MockReport`)은 범위에서 뺐다 (사용자 승인 2026-11-16).

에러 형식은 모든 엔드포인트 공통으로 `{ error: { code: string; message: string } }` + 4xx/5xx 다.

## 5. UI 불변식 (AG 가 지킨다)

- 외부 콘텐츠를 렌더링하는 모든 곳에 `Attribution` 배지(출처·라이선스·원본 링크)를 둔다. M4 DOM 검사 대상이다.
- 자체 제작 소스(`kind: original`, eip 카드)도 같은 배지를 단다. `attribution` 문자열에 "실제 기출 아님" 이 들어 있으므로(스키마), 그 문자열을 줄이지 말고 보인다.
- NotebookLM이 만든 해설에는 "NotebookLM 생성" 표기를 붙인다 (`generatedBy`).
- `status: draft` 강의 파일의 생성 콘텐츠(`summaryKo`, `syllabus`, `slideUnits`, `readingParagraphs`)는 학습자 화면에 보이지 않는다. 영상과 YouTube 챕터 이동만 남긴다. 검수를 통과한 `reviewed` 이상만 노출한다 (사용자 결정 2026-11-16). 가리는 곳은 데이터 로더다: draft 면 필드 자체를 빼서 HTML·RSC payload·JS 번들에 싣지 않는다. 개발 미리보기는 서버 전용 플래그 `STUDY_SHOW_DRAFT=1` 로만 켠다.
- 강의 영상은 YouTube 임베드만 쓴다. 세그먼트를 클릭하면 `startSec` 로 이동한다.
- 375px·1440px 에서 가로 스크롤이 없어야 한다.
- 로그인·계정이 없는 단일 사용자 앱이다 (주인 결정 2026-12-01). 복습은 API 모드(`STUDY_API_URL`)에서 로그인 없이 저장하고, 파일 모드에서는 저장하지 않는 데모라고 화면에 밝힌다. 문항 화면의 서술형 답안 제출·꼬리질문도 로그인 없이 한다(주인 지시 2026-12-10: 면접 질문을 UI 에서 풀 수 있어야 한다). 답안은 서버로 보내지 않고 모범답안과 비교만 하며, 채점 API 가 생기기 전에는 점수를 지어내지 않는다. 문항 화면의 FSRS 평가는 API 모드에서 그 자리에서 저장한다. 4지선다(mcq)는 결정적 채점(§3.2)이라 로그인 없이 제출하고, 정답·해설은 채점 응답으로만 받는다. 오답이면 FSRS 평점을 Again(1)으로 고정한다.
- 복습 큐도 카드 draft 를 숨기지 않고 `검수 전 (draft)` 배지를 단다 (문항 화면과 같다). draft 에서 빼는 것은 위 강의 생성 콘텐츠뿐이다.
