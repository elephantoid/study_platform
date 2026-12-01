# 강의 근거 검증 파이프라인

강의 영상을 한국어 학습 글로 바꿀 때 **문장마다 자막 cue 를 인용하게 하고, 인용으로 뒷받침되는 문장만 남기는** 파이프라인이다. 정밀도는 초안 도구가 아니라 검증기에서 나온다. 설계 근거는 2026-12-01 조사 보고서(NotebookLM 초안 + 자막 근거 검증)다.

**지금 있는 것 (PR 1):** 근거 팩, claims 원장 스키마, 결정적 검사, 회귀 하네스. 모델 호출은 없다. `content/lectures/` 는 읽기만 한다.

## 주인 결정 (2026-12-01)

1. 초안은 자막만 넣는 API 초안이 기본이다. NotebookLM 출력 붙여 넣기는 선택 입력이다.
2. 다른 계열 판정자 2명이 모두 `supported` 일 때만 문장을 남긴다.
3. 강의 밖 보충 문장은 쓰지 않는다. 인용하지 못하는 문장은 버린다.
4. 모델 호출은 ai-harness 구독 CLI(`ai`)를 재사용한다. 비용 상한은 강의당 호출 수와 쿼터 예산으로 건다.
5. 첫 회 사람 라벨은 층화 표본 약 210건이다.

미정: 생성 문장 필드(`summaryKo`, `slideUnits[*]` 텍스트)를 누가 쓰는가(파이프라인 렌더 또는 AG). PR 1 은 강의 파일을 쓰지 않으므로 이 결정이 필요 없다.

## 단계

```
RAW_DIR/yt/<lid>.json ──P1 lecture-pack──▶ work/<lid>/pack/evidence.{json,txt}      [결정적, PR 1]
                                             │  cue ID c0001… (transcriptSha256 에 고정)
초안기 (api | paste) ──P2 lecture-draft──▶ claims.draft.json (lecture-claims@1)    [PR 2]
                                             │
                       P3 lecture-check ──▶ work/<lid>/checks/<sha12>.json          [결정적, PR 1]
                                             │  dropped / pending + 경보
                       P4 lecture-judge ──▶ judges[] 2계열, J2 재지정              [모델, PR 3]
                       P5 xreview       ──▶ 파일 단위 교차 검수                     [모델, PR 3]
                       P6 render        ──▶ content/lectures/… (kept 만)            [계약 변경 후, PR 4]
```

`RAW_DIR` 는 `~/.cache/study-platform/raw` 이고 `STUDY_RAW_DIR` 로 바꿀 수 있다. `work/` 에는 자막 원문이 들어가므로 **어떤 경우에도 commit 하지 않는다** (CONTRACT §3.1, `summary_link`). 저장소에는 스키마, 코드, 직접 쓴 가짜 자막 fixture, 원문 인용이 없는 회귀 라벨만 둔다.

## 실행

```sh
cd pipeline
uv run ingest lecture-pack --only cme295-2025au-l01      # --only 없으면 RAW_DIR/yt 전부. 챕터 없는 강의는 skip
uv run ingest lecture-check --claims path/to/claims.json # 원장 검증 → 검사 → work/<lid>/checks/ 에 저장
uv run ingest lecture-regress --fetch                    # 실패본(ddf2e2e)을 git 에서 꺼내 RAW_DIR 에 두고 측정
```

같은 입력이면 같은 파일이 나온다. 시각이나 난수를 쓰지 않는다. 검사 결과 파일 이름은 입력 원장의 sha256 앞 12자다. `lecture-*` 는 `ingest all` 에 들어가지 않는다.

## 근거 팩 (`study_pipeline/lecture/pack.py`)

- cue ID 는 cue 순번(`c%04d`, 1부터)이다. `transcriptSha256` 은 cue 목록 `(s, e, t)` 의 해시다. 자막을 다시 받아 해시가 바뀌면 그 원장의 모든 문장이 `transcript-changed` 로 떨어진다(D1).
- cue 는 시작 시각이 들어가는 챕터에 속한다. 챕터가 없는 강의는 팩을 만들지 않는다. AG 가 구간을 먼저 나눠야 한다(CONTRACT §3.1).
- `evidence.txt` 는 `[c0412 12:34.5] text` 형식이다. 초안기 입력(API 프롬프트, NotebookLM 텍스트 소스)으로 쓴다.
- `meta`(강의계획서·덱, ID `m01…`)는 자리만 있다. 아직 채우는 단계가 없어서 메타 문장은 모두 D8 에서 떨어진다.

## claims 원장 (`pipeline/schemas/lecture-claims.schema.json`)

- claim 하나는 한국어 문장 하나다. `cites` 는 cue 범위 `{from, to}` 또는 메타 출처 `{meta}` 다.
- `field` 는 렌더될 위치다. 형식은 `segments/<sNN>[/units/<uNN>]/<필드>[/<i>]`, `syllabus/<필드>`, `body/<i>` 다. 필드 이름은 `content/schema.json` 의 `segment`·`slideUnit`·`syllabus` 를 따른다.
- `kind` 는 `lecture | meta` 뿐이다. `supplement` 는 없다(결정 3).
- `status`:
  - `pending`: 결정적 검사를 통과하고 판정을 기다리는 상태.
  - `dropped`: `dropReasons` 가 필수다.
  - `kept`: 서로 다른 계열 판정 2개가 모두 `supported` 여야 한다(결정 2). 스키마는 2개 이상과 `supported` 를, `ledger.validate` 는 계열이 서로 다른지를 강제한다. PR 1 에는 판정자가 없으므로 어떤 문장도 `kept` 가 되지 않는다.
- `judges[]` 의 형식은 정해 두었지만 PR 1 에서는 비워 둔다. 원장에는 자막 원문을 넣지 않는다. 검사 결과의 `token` 도 문장 쪽 단어다.
- `content/schema.json` 과의 관계: 원장은 파이프라인 소유의 별도 파일이다. 강의 파일은 kept 문장을 렌더한 결과가 된다. 둘을 잇는 `generation.claimsRef` 는 계약 변경 사항이라 PR 4 에서 다룬다(아래 제안 목록).

## 결정적 검사 (`study_pipeline/lecture/checks.py`)

| ID | 검사 | 결과 |
|---|---|---|
| D1 | 해시 일치, lecture 문장은 cue 인용 1개 이상, 범위 3개 이하, 범위당 90초 이하, 존재하는 cue | drop (`no-citation` 등) |
| D2 | 인용이 문장의 구간 안(±30초) | drop |
| D3 | 범위가 앞으로 흐르고 겹치지 않음 / 같은 필드 안에서 문장 순서가 30초 넘게 거꾸로 가면 경보 / 카드 `timestampSec` 이 구간 안에 있고 단조 증가 | drop / 경보 |
| D4 | 영문 용어가 인용 cue ±60초에 있음. 대소문자·하이픈 무시, 복수형, 2~3단어 결합(SWE-bench), 약어 머리글자, 6자 이상은 편집 거리 1, 별칭(`pipeline/overrides/aliases.yaml`) | 경보 |
| D5 | 숫자(ISO 날짜, 1,600, 95%, "다섯 가지" 같은 한국어 수사)가 인용 cue ±60초에 있음. 영어 수사("one thousand six hundred", "fifty percent")도 셈 | 경보 |
| D6 | 슬라이드 번호는 PDF 덱이 있을 때만 쓸 수 있고 `deckPageCount` 이하여야 함. 홈페이지 URL 은 덱이 아니다. 파일 단위로는 기존 `check.slide_provenance` 를 재사용 | drop |
| D7 | 자막 12단어 연속 복사. `ingest check` 와 같은 함수(`check.find_copy`·`shingles_of`) | drop |
| D8 | 메타 문장은 팩의 `m*` 출처를 인용해야 하고 값(날짜·숫자·용어)이 그 출처에 있어야 함 | drop |
| D9 | 한 문장, 200자 이하, `;` 없음 | drop |
| D10 | 구간별 인용 cue 비율과 인용 없는 30초 블록(누락 탐지 입력) | 보고 |
| D11 | "보충(강의 밖)" 표기 문장 금지(결정 3) | drop |

D4·D5 는 drop 이 아니라 경보다. ASR 표기(Reflexion/reflection)와 의역 때문에 오탐이 있어서, 판정자에게 신호로 넘긴다. 별칭은 강의가 실제로 그 말을 했다는 근거가 있을 때만 추가한다.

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
- 놓친 39건(그중 17건은 다른 이유로 같은 필드가 떨어짐)은 한국어로만 쓴 반대 서술과 일반론, 누락, 기술 오류다. 이것이 판정 단계(PR 3)가 필요한 이유다.
- 지적이 없는 위치에서 걸린 27건의 내역:
  - 19건: 본문에 적힌 지어낸 슬라이드 번호다. 실제로 틀린 내용이지만 라벨은 `slideRange`·`slideNumberLabel` 위치로만 잡혀 있다.
  - 7건: 맞는 메타(강사·강의 번호·강의계획서 URL·원논문 링크)다. 메타 출처가 아직 없어서 함께 떨어졌다.
  - 1건: 숫자 경보다.
- `pytest` 는 이 기준선을 하한(ratchet)으로 검사한다. 실패본과 자막이 없는 머신(CI 포함)에서는 skip 한다.

## 알려진 한계

- **ai-harness 사용 위험(결정 4):**
  - 구독 CLI(Codex·Antigravity 등)를 자동 파이프라인에서 호출하는 것이 각 구독 약관에 맞는지 **확인하지 못했다**.
  - CLI 는 temperature 와 seed 를 고정할 수 없고, 버전이 바뀌면 모델도 조용히 바뀐다. 그래서 재현성이 낮다. 판정 결과는 `(claim 텍스트, 인용 범위, transcriptSha256, 모델, promptId)` 키로 캐시해서 같은 입력은 다시 부르지 않는다(PR 3).
  - 비용 상한은 강의당 호출 수(claim 수 × 판정자 2 + 재지정 + 교차 검수)와 프로바이더별 쿼터 예산으로 건다. 실행 전에 예상 호출 수를 출력하고, 상한을 넘으면 실행하지 않는다.
  - 모델 이름이 소리 없이 사라질 수 있다. 판정 전에 `ai doctor` 로 role 을 확인한다.
- 자막 원문을 외부 모델에 보내는 것과 `summary_link` 라이선스의 관계는 법적 판단이라 미확인이다. 원장에는 원문을 넣지 않는다.
- D4·D5 는 한국어로만 쓴 반대 서술("과제 있음", "4대"가 아닌 문장의 의미)을 못 잡는다. 정밀도는 판정 단계가 만든다.
- 자막이 틀리면 근거도 틀린다. 자동 자막 3편은 `track` 으로 구분한다.
- 회귀 라벨은 필드 단위라서 strict 수치는 문장 단위 정밀도가 아니다. 문장 단위 측정은 사람 라벨(결정 5, PR 5)에서 한다.
