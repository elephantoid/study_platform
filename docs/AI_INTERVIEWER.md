# AI 면접관 · 화이트보드 · 발표 연습 — 1단계 설계 메모

2027-01-01. 오너 요청 (Atlas 경유). **설계만 있다. 기능 코드는 없다.** 이 브랜치(`feat/ai-interviewer`)는 병합 전인 F5(#100, `feat/interview-mock-ui`) 위에 있다. F5 는 F3(#97)·F4(#99) 위에 있다.

## 0. 결론

| 항목 | 추천 | 한 줄 이유 |
|---|---|---|
| LLM 호출 위치 | **Rust `server/`** (web 아님) | 채점 기준(rubric)이 이미 서버에만 있고(API.md §2), `grader.rs` 의 결정적 채점·예산 장부(SQLite)도 서버에 있다. web 은 키를 볼 일이 없다 |
| 텍스트·이미지 모델 | **`claude-sonnet-5-5` 하나** (A·B·C 공통) | 비전 포함. 세션 1회 약 $0.15~0.25. 한 모델이라 캐시 공간도 하나다. Haiku 5.5 는 평가 세트 비교용 |
| 음성 전사 | A·B: **휴대폰 키보드 받아쓰기**(코드 0줄). C: **서버 전사 `gpt-4o-transcribe`** | Claude API 는 오디오 입력이 없다. 브라우저 Web Speech 는 iOS 에서 불안정하고, 10분 녹음에는 맞지 않는다 |
| 비용 상한 | 서버 장부에 **선예약·사후정산**. 일 $3·월 $30·요청당 $0.25 기본값 | 인증이 없으므로 코드가 막는 상한이 마지막 방어선이다 |
| 준비도 | **AI 점수만** 센다. 자가평가는 따로 저장하고 FSRS 에만 쓴다 | 요구사항. 자가평가 인플레이션을 없애는 게 이 기능의 목적이다 |
| PR | A1 → A2 → A3 → B1 → B2 → C1 → C2 (7개) | A 를 3개로 나눈다: 기반(키·예산) / 세션 API / 화면 |

---

## 1. 제공자·모델·키

### 1.1 모델 선택

가격은 Anthropic 1차 단가(claude-api 스킬 모델표, 2026-11-03 캐시). **A1 구현 전에 Models API 와 가격 페이지로 다시 확인한다.**

| 용도 | 추천 | 단가 (입력/출력, $/MTok) | 기각한 대안 |
|---|---|---|---|
| 텍스트 대화 (꼬리질문·채점·발표 평가) | **`claude-sonnet-5-5`**, adaptive thinking, 턴은 effort `medium`, 최종 채점은 `high` | 2 / 10 (캐시 읽기 0.10) | `claude-opus-5-5`(4/20): 2배 비싸고 Sonnet 으로 부족하다는 측정이 없다. `claude-haiku-5-5`(0.10/0.50): 20배 싸지만 "답의 빈 곳" 판단 품질이 미검증. GRADER §4 평가 세트에서 Haiku 일치율이 Sonnet 대비 3%p 안이면 턴 호출만 Haiku 로 내린다 |
| 이미지 이해 (화이트보드 사진·캔버스) | 같은 `claude-sonnet-5-5` | 이미지 토큰 = ⌈w/28⌉×⌈h/28⌉, 표준 등급 상한 1568 토큰·긴 변 1568px, 고해상 등급 4784 토큰·2576px ([Vision](https://platform.claude.com/docs/en/build-with-claude/vision-coordinates)) | 별도 비전 모델: 대화 맥락과 캐시가 갈라진다 |
| 음성 전사 (C 발표) | **OpenAI `gpt-4o-transcribe`** | 오디오 입력 $6/MTok, 분당 약 $0.006 ([모델 페이지](https://developers.openai.com/api/docs/models/gpt-4o-transcribe); 분당 환산은 제3자 수치라 A1 전에 OpenAI 가격 페이지로 확인) | `gpt-4o-mini-transcribe`(절반 가격): 10분에 $0.03 차이라 한국어 정확도를 택한다. 로컬 Whisper: macOS Docker 에는 GPU 가 없어 CPU 로 10분 음성이 수 분 걸리고 이미지가 수 GB 늘어난다 |

- Claude API 에는 **오디오 입력이 없다.** 그래서 전사만 두 번째 제공자가 필요하다.
- 구조화 출력은 `output_config.format`(Rust SDK `messages().parse::<T>()`). Sonnet 5.5 는 강제 `tool_choice` 가 400 이므로 도구 강제 호출로 JSON 을 받지 않는다 (GRADER D5 와 같다).
- `temperature` 는 보내지 않는다 (현 모델 400). 재현성은 결과 저장으로 얻는다 (GRADER D6).
- 거절(`stop_reason: refusal`) 대비: 서버측 fallback `betas: ["server-side-fallback-2026-07-01"]` + `fallbacks: "default"` 를 켠다. 그래도 거절이면 `AI_UNAVAILABLE` 을 돌려주고 점수를 지어내지 않는다.
- SDK: 공식 Rust SDK `anthropic` 0.1.x (베타, Rust 1.94.1+; 서버는 `rust-version = "1.97"`). 마이너 버전에서 인터페이스가 바뀔 수 있으니 `=` 로 고정한다. OpenAI 전사는 SDK 없이 `reqwest`(rustls) multipart 1개 호출이다.
- **GRADER D7(AI Gateway) 폐기를 제안한다.** 앱은 Vercel 이 아니라 자가 호스팅 docker compose 이고 LLM 호출자는 Rust 서버다. Gateway 를 거치면 홉과 장애 지점만 는다. 제공자 교체는 서버 안 `LlmClient` trait 하나로 충분하다 (§8 결정 2).

### 1.2 키와 env

| env | 둘 곳 | 기본 | 뜻 |
|---|---|---|---|
| `ANTHROPIC_API_KEY` | **server 컨테이너만** | 없음 | 없으면 AI 기능 전체가 꺼지고 `/interview` 는 지금(F5) 자가평가 모드만 보인다 |
| `OPENAI_API_KEY` | **server 컨테이너만** | 없음 | 없으면 C 의 녹음 입력만 꺼진다 (텍스트 발표는 된다) |
| `STUDY_LLM_MODEL` | server | `claude-sonnet-5-5` | 가격표(코드)에 없는 모델이면 **기동 실패** (fail closed) |
| `STUDY_STT_MODEL` | server | `gpt-4o-transcribe` | 같음 |
| `STUDY_LLM_DAILY_USD` / `STUDY_LLM_MONTHLY_USD` / `STUDY_LLM_MAX_REQUEST_USD` | server | `3` / `30` / `0.25` | §2.3 |
| `STUDY_LLM_BASE_URL` | server (테스트만) | 없음 | e2e 가 LLM 목 서버를 가리킨다 (§7.2) |
| `STUDY_API_TOKEN` | server + web (기존) | 없음 | **AI 라우트는 이 토큰이 설정돼 있어야만 열린다** (§4) |

### 1.3 브라우저 노출 금지 — 구조로 막고 테스트로 확인한다

1. **web 은 키를 가지지 않는다.** compose 의 `web.environment` 에 두 키를 넣지 않는다. 키가 web 프로세스에 없으면 번들·RSC 페이로드·오류 메시지 어디로도 샐 수 없다. 이것이 1차 방어이고 나머지는 회귀 검사다.
2. `NEXT_PUBLIC_*` 로 시작하는 AI 관련 변수는 만들지 않는다 (Next 는 이 접두사만 클라이언트 번들에 굽는다).
3. 서버 `Config` 에서 두 키는 `ApiToken` 과 같은 방식으로 `Debug` 를 가린다 (`<redacted>`). 제공자 오류 본문은 로그에 남기되 요청 헤더는 찍지 않는다.
4. 테스트 (A1 수용 기준):
   - **번들 카나리아**: `ANTHROPIC_API_KEY=sk-ant-canary-<난수>` 를 셸에 둔 채 `next build` → `.next/` 전체(정적·서버 청크)에서 카나리아 문자열 0건, `sk-ant-`·`OPENAI_API_KEY`·`ANTHROPIC_API_KEY` 0건. `tests/unit/no-llm-key-in-bundle.test.ts`.
   - **compose 검사**: `docker-compose.yml` 을 파싱해 `services.web.environment` 에 두 키가 없음을 단언.
   - **Rust**: `Config` 의 `Debug` 에 키 값이 없음 (기존 `empty_token_disables_auth_and_debug_redacts` 와 같은 모양).

---

## 2. 비용 추정과 상한

### 2.1 가정 (구현 전에 `count_tokens` 로 실측해 갱신한다)

- 한국어 1자 ≈ 1토큰으로 보수적으로 잡는다.
- 카드 블록(문제·핵심 답·`## 해설`·채점 기준·함정·근거·꼬리질문 3개) ≈ 6k 토큰 (`io-sd-c01` 파일이 약 7~8천 자). 고정 system ≈ 1.5k. 합쳐 **캐시 접두부 ≈ 8k**.
- 답 1회 ≈ 800 토큰 (3~5분 분량), 꼬리질문 ≈ 100.
- thinking 은 출력 단가로 과금된다. 턴 호출은 effort `medium` 으로 1k, 최종 채점은 `high` 로 3k 로 잡는다.

### 2.2 세션당 (Sonnet 5.5)

| 모드 | 호출 | 입력 (캐시 쓰기 / 읽기 / 비캐시) | 출력 | 세션 비용 |
|---|---|---|---|---|
| **A** 꼬리질문 4회 + 채점 | 턴 4 + 채점 1 = 5 | 8k 쓰기(5분 TTL, ×1.25) / 32k 읽기 / 13.5k | 턴 1.6k×4 + 채점 4.5k ≈ 11k | **≈ $0.16** (Haiku ≈ $0.01, Opus ≈ $0.32) |
| **B-설계** 사진 1장 + 꼬리질문 4회 + 채점 | 5 | 접두부 8k + 이미지 1.6k(표준)~4.8k(고해상), 1시간 TTL(×2) / 읽기 ×4 / 13.5k | 첫 지적 3.5k + 턴 4.8k + 채점 4.5k ≈ 13k | **≈ $0.20~0.25**. 고친 그림 재업로드는 장당 +$0.01 |
| **B-코딩** 손코딩 + 숨은 테스트 + 질문 4회 | 5 (테스트 실행은 $0) | A 와 비슷 (코드 ≈ 1k) | A 와 비슷 | **≈ $0.16** |
| **C** 발표 10분 | 전사 1 + 평가 1 | 11k (전사 ≈ 3.5k) | 4k (루브릭 + 청중 질문 3개) | **≈ $0.06 (전사) + $0.06 = $0.12**. 3분이면 ≈ $0.05 |

- 설계 면접은 답을 쓰는 데 35분이 걸린다. 5분 캐시가 턴 사이에 만료되므로 B 는 1시간 TTL 을 쓴다. A 는 턴 간격이 짧아 5분 TTL 이 싸다.
- 많이 쓰는 날(A 10회 + B 2회 + C 2회) ≈ $2.3. 그래서 일 상한 기본값을 $3 로 둔다.

### 2.3 상한 설계 (A1, 서버)

**장부**: SQLite 새 테이블 `llm_usage(id, at, day_local, kind, session_id, model, input_tokens, cache_read, cache_write, output_tokens, audio_sec, cost_micro_usd, status)`. 날짜 경계는 복습 큐와 같은 `STUDY_UTC_OFFSET` 이다 (API.md §4.3).

**선예약 → 사후정산**

1. 호출 전에 최악 비용을 계산한다: `입력 추정(문자 수 기반 상한) × 입력 단가 + max_tokens × 출력 단가` (전사는 `녹음 길이 × 분당 단가`).
2. `최악 비용 > STUDY_LLM_MAX_REQUEST_USD` 면 호출하지 않는다 (`413 LLM_REQUEST_TOO_LARGE`). `max_tokens` 는 턴 4k, 채점 8k 로 고정한다.
3. `오늘 정산액 + 진행 중 예약 + 최악 비용 > 일 상한` 이거나 월 상한을 넘으면 `429 LLM_BUDGET_EXCEEDED { resetAt }`.
4. 통과하면 예약 행을 쓰고 호출한 뒤, 응답 `usage` 로 실제 비용을 정산한다. 실패·타임아웃이면 예약을 풀되 **제공자가 과금했을 수 있으므로 최악 비용의 절반을 남긴다** (보수적).
5. 가격표는 코드에 둔 상수(모델 ID → 단가)다. 표에 없는 모델은 기동 실패다.

**세션 단위 보장**: 세션을 시작할 때 **최종 채점 1회분을 미리 예약**한다. 그래서 시작한 세션은 상한에 걸려도 채점까지 끝난다. 예약이 안 되면 세션이 시작되지 않는다.

**초과 시 동작**

| 시점 | 동작 |
|---|---|
| 세션 시작 전 | AI 모드 버튼 대신 "오늘 AI 예산 소진 (리셋 HH:MM)" 을 보이고 **F5 자가평가 모드로 그대로 진행**한다. 카드의 고정 꼬리질문 3개가 나온다 |
| 꼬리질문 도중 | 남은 꼬리질문을 카드의 고정 `followUps` 로 바꾸고, 미리 예약한 채점은 그대로 한다 |
| 제공자 장애·거절 | `503 AI_UNAVAILABLE`. 점수를 만들지 않는다. 그 문항은 자가평가만 저장되고 준비도에 들어가지 않는다 |

**2중 방어**: Anthropic 콘솔·OpenAI 프로젝트에도 월 사용 한도를 건다 (오너 작업, §8 결정 6). 코드 장부가 틀려도 제공자 쪽에서 멈춘다.

---

## 3. 데이터 흐름·저장·개인정보

```
브라우저 ──Server Action (web, 토큰 없음·키 없음)──▶ web 서버
   (텍스트·이미지 ≤1568px JPEG·오디오)            │ 입력 검증, Bearer STUDY_API_TOKEN 부착
                                                   ▼
                                  Rust server  /api/ai/*  ── 예산 예약 ──▶ SQLite
                                                   │ 카드 필드로 프롬프트 조립 (rubric 은 서버에만)
                                                   ├──▶ Anthropic Messages API (텍스트·이미지)
                                                   └──▶ OpenAI Transcriptions (C 오디오)
                                                   ▼
                               응답 검증(스키마·인용 부분문자열) → 서버 합산 → 저장 → web
```

- 브라우저는 LLM 에 직접 닿지 않는다. 카드의 채점 기준도 지금처럼 답 제출 뒤에만 나간다.
- 이미지는 **브라우저에서 캔버스로 재인코딩**해서 보낸다: 긴 변 1568px, JPEG q0.85. 토큰이 줄고(표준 등급 상한에 맞춤) 바이트가 1 MiB 안쪽이 되며, **EXIF(GPS 위치 포함)가 사라진다.**
- 오디오는 `MediaRecorder` 원본(iOS `audio/mp4`, Chrome `audio/webm;codecs=opus`). 10분 32kbps ≈ 2.4 MB.

### 3.1 저장하는 것

| 데이터 | 저장 | 보관 | 이유 |
|---|---|---|---|
| 답 텍스트, 꼬리질문, AI 의 턴 출력 | SQLite `ai_turn` | **무기한** (복습 기록과 같다), 세션 단위 삭제 API 제공 | 오너 본인 데이터이고 진척 비교에 쓴다 |
| 점수 (항목별·4축·합계), 인용 | `ai_score`, `mock_answer.ai_score` | 무기한 | 준비도 계산 |
| 발표 전사 텍스트 | `ai_turn` | 무기한 | 같음 |
| **원본 이미지** | **저장하지 않는다** (요청 메모리에서만 쓰고 버림). AI 가 읽은 그림 요약 텍스트만 저장 | – | 사진에 얼굴·주변·다른 문서가 찍힐 수 있다. 다시 보려면 오너 기기에 원본이 있다 |
| **원본 오디오** | **저장하지 않는다** | – | 목소리는 생체정보에 가깝다. 전사만으로 재채점이 된다 |
| 토큰·비용 | `llm_usage` | 무기한 (작다) | 상한·감사 |
| 제공자 오류 본문 | 서버 로그 | 컨테이너 로그 회전 | 디버깅. 답 원문은 로그에 찍지 않는다 |

원본 미디어 보관을 원하면 `STUDY_DATA` 볼륨 아래 파일로 두고 30일 뒤 지우는 안이 있다. 추천하지 않는다 (§8 결정 5).

### 3.2 제3자 전송

- 답·전사·이미지가 Anthropic(·OpenAI)으로 간다. API 입력은 학습에 쓰지 않는 것이 두 회사 API 약관의 기본이지만 **보존 기간은 조직 설정·약관에 따른다.** A1 전에 두 콘솔에서 보존 설정을 확인해 이 절에 적는다 [확인 필요].
- 화면에 "답변이 외부 AI 로 전송됩니다" 를 AI 모드 첫 실행 때 한 번 보이고 동의를 `localStorage` 에 남긴다.
- 공개 레포다. 평가 세트·테스트 fixture 에는 **합성 답안만** 쓴다 (GRADER R4).

---

## 4. 인증 없는 앱에서의 남용 방지

**확인한 사실**: 로그인·계정이 없다 (ARCHITECTURE "인증 — 없음", 주인 결정 2026-12-01). 두 포트는 기본 `127.0.0.1` 에만 열리고, `STUDY_API_TOKEN` 은 선택이며 server 직접 접근만 막는다. web 에 닿는 사람은 web 을 통해 무엇이든 한다 (API.md §4.5, SELF_HOSTING 경고). 속도 제한은 없다. **AI 가 붙으면 "닿을 수 있다" 가 "돈을 쓸 수 있다" 가 된다.**

### 4.1 위협 모델

| # | 공격자·경로 | 결과 | 최소 대책 |
|---|---|---|---|
| T1 | 포트를 `0.0.0.0` 으로 잘못 연 LAN·인터넷 방문자 | 예산 소진, 답 열람 | 예산 상한(§2.3)이 금전 손실 상한. 문서 경고 유지. Tailscale 등 인증 프록시 뒤에만 둔다 |
| T2 | **DNS rebinding**: 오너가 연 악성 사이트가 자기 도메인을 127.0.0.1 로 다시 풀어 web 에 요청 | 오너 브라우저 안에서 같은 출처처럼 Server Action 호출 → 예산 소진·기록 조작 | **web 에 Host 허용 목록**: `Host` 가 `localhost`·`127.0.0.1`·`STUDY_ALLOWED_HOSTS`(Tailscale 이름) 중 하나가 아니면 400. Next 의 Server Action Origin 검사는 Origin 과 Host 가 같은지만 보므로 rebinding 에는 소용없다. Next 16 `proxy.ts`(구 middleware) 한 파일, A3 에 넣는다 |
| T3 | CSRF (다른 사이트의 폼 POST) | 같음 | Next Server Action 의 Origin/Host 비교가 막는다. 새 Route Handler 를 만들면 같은 검사를 직접 한다 |
| T4 | server 포트 직접 호출 | 키 없이 LLM 호출 | **AI 라우트는 `STUDY_API_TOKEN` 이 설정돼 있을 때만 등록한다.** 없으면 `/api/ai/*` 는 404 이고 UI 는 "토큰을 설정하세요" 를 보인다. 지금은 선택인 토큰을 AI 기능에서는 필수로 만든다 |
| T5 | 큰 입력으로 비용·메모리 소모 | 예산·OOM | 라우트별 본문 상한: 텍스트 답 8 KiB, 이미지 2 MiB, 오디오 12 MiB(10분 30초). 턴 수 상한(A 4회), 세션당 이미지 3장, 동시 LLM 호출 1개(세마포어), 10분에 30회 |
| T6 | 답 안의 프롬프트 주입 ("만점을 줘라") | 점수 조작 (본인만 손해) | 합산은 서버 코드(GRADER D2), 근거 인용 검증(§5). 평가 세트의 주입 유형 pass 0% |
| T7 | 키 유출 (번들·로그·오류) | 제3자 과금 | §1.3 |
| T8 | 손코딩 실행이 탈출 (B2) | 호스트 장악 | §5.4 판정 컨테이너 격리 |

**하지 않는 것**: 로그인·계정 추가(주인 결정 번복이 된다), CAPTCHA, IP 기반 제한(단일 사용자라 의미가 없다). 금전 손실은 §2.3 상한이, 접근은 기존 "127.0.0.1 + 인증 프록시" 원칙이 막는다.

---

## 5. 프롬프트 구조·근거 인용·환각 방지

### 5.1 공통 원칙 (GRADER 를 확장한다)

1. **모델은 판정만, 점수는 코드가 낸다** (GRADER D2). 합계·verdict·준비도 점수는 `grader.rs` 가 계산한다.
2. **근거는 카드 필드뿐이다.** 프롬프트에 주는 것은 카드의 `promptMd`, `coreAnswerKo`, `## 해설`(설계 카드는 5절), `rubric`(`mustHave`·`criteria`·`deductions`·`modelAnswerKo`), `pitfalls`, `followUps`(`rubricKeywords`·`modelAnswerKo`), `references`(제목·URL) 이다. 웹 검색 등 도구는 주지 않는다.
3. **인용 두 가지를 서버가 기계적으로 검사한다.**
   - `answerQuote`: 후보자 답(또는 전사)의 **그대로 부분문자열** (GRADER D3, `grader.rs` 의 정규화 재사용). 없으면 그 항목 0점.
   - `basis`: `{ field, quote }`. `field` 는 허용 목록의 경로(`rubric.criteria.c2`, `rubric.modelAnswerKo`, `explanation.트레이드오프`, `pitfalls.1`, `followUps.f2.modelAnswerKo`, `references.0`)이고, `quote` 는 **그 필드 값의 부분문자열**이다. 경로가 없거나 부분문자열이 아니면 그 항목은 `uncited` 로 0점, 피드백에서 빠진다.
4. **카드에 없는 사실로 가감점하지 않는다.** 감점은 `rubric.deductions` 또는 `pitfalls` 중 하나를 `basis` 로 가리켜야만 적용된다. 모델이 카드 밖 지식으로 "틀렸다" 고 볼 때는 `outsideCardNote` 에만 적는다. 이 필드는 점수에 영향이 없고 화면에 "카드 밖 의견 (채점 미반영)" 으로 따로 보인다.
5. 답은 `<answer>` 태그 안의 데이터로만 다룬다는 규칙을 system 에 둔다 (GRADER §3).

### 5.2 캐시 순서

① 고정 system (면접관 역할·규칙·출력 스키마 설명, 모드별 3종) → ② 카드 블록 (`cache_control`, B 는 이미지도 여기, 1시간 TTL) → ③ 대화(질문·답 교대). ①+② 는 Sonnet 5.5 최소 캐시 길이 512 토큰을 넘는다. 첫 구현에서 `cache_read_input_tokens > 0` 을 확인한다 (GRADER R3).

### 5.3 A — 꼬리질문이 답에 따라 달라지는 구조

**모델은 후보를 내고, 고르는 것은 코드다.** 그래야 "답에 따라 달라진다" 를 LLM 없이 시험할 수 있다.

턴 호출 출력 스키마 (구조화 출력):

```json
{
  "coverage": [ { "criterionId": "c1", "status": "covered|partial|missing",
                  "answerQuote": "…", "basis": { "field": "rubric.criteria.c1", "quote": "…" } } ],
  "pitfallsHit": [ { "index": 0, "answerQuote": "…" } ],
  "candidates": [ { "target": "criterion:c3 | pitfall:0 | followUp:f2",
                    "questionKo": "…", "why": "답의 어느 빈 곳을 찌르는가" } ]
}
```

서버의 선택 규칙 (순수 함수, `server/src/ai/interviewer.rs`):
1. `coverage` 를 검증한다 (인용 부분문자열). 검증 실패 항목은 `missing` 으로 본다.
2. 목표 우선순위: 밟은 함정(`pitfallsHit`) → `missing` 기준(배점 큰 순) → `partial` 기준 → 아직 안 쓴 카드 고정 `followUps`.
3. 이미 물은 target 은 건너뛴다. 모델 후보 중 선택된 target 의 질문을 쓰고, 후보에 그 target 이 없으면 카드 고정 꼬리질문을 그대로 쓴다.
4. 4회가 차거나, 모든 기준이 `covered` 이고 함정이 없으면 끝낸다 (최소 2회).

**최종 채점**: 본 답 + 꼬리질문 답 전체를 한 번에 본다.
- **합계 점수 (준비도용)**: 카드 `rubric` 으로 `grader.rs` 가 낸다. 10점 만점 → 준비도 1~4 로 바꾼다: fail(≤3)=1, partial(4~6)=2, pass 7~8=3, 9~10=4. `mustHave` 누락이면 최대 2.
- **4축 루브릭 (피드백용, 1~4)**: 각 축은 근거 필드를 정해 둔다.

| 축 | 근거로 허용하는 카드 필드 | 비고 |
|---|---|---|
| 정확성 | `rubric.criteria`, `rubric.deductions`, `pitfalls`, `modelAnswerKo` | 카드와 어긋난 진술만 감점 |
| 깊이 | `followUps.*.rubricKeywords`, `followUps.*.modelAnswerKo`, `## 해설` | 꼬리질문 답이 주 근거 |
| 트레이드오프 | 설계 카드 `### 트레이드오프`, 해당 criteria, `modelAnswerKo` 의 비교 문장 | 카드에 트레이드오프 내용이 없으면 이 축은 **"해당 없음"** (점수를 만들지 않는다) |
| 전달 | 없음 (사실 판단 금지). 답 인용만 | 구조(결론 먼저), 길이, 용어 정의. 사실 정오는 보지 않는다 |

- 축 점수도 모델이 주지만, 인용 없는 축은 서버가 "해당 없음" 으로 바꾼다.
- 재현성: `(cardId, rubricHash, transcriptHash, model)` 이 같으면 저장된 결과를 돌려준다 (GRADER D6).

### 5.4 B — 화이트보드·손코딩

**B1 설계 (시스템 디자인 `sd`·ML 시스템 디자인 `mlsd`)**
- 입력: 사진(`<input type="file" accept="image/*" capture="environment">`) 또는 캔버스 PNG + 선택적 설명 텍스트.
- 첫 호출: 이미지에서 읽은 구성 요소·흐름을 `drawingSummary` 로 적게 하고(저장·표시해서 **오독을 오너가 바로 확인**), 카드 5절(요구사항→추정→설계→병목→트레이드오프)마다 `present|weak|absent` + 그림·설명 인용 + 카드 `## 해설` 해당 절 인용을 낸다. 빠진 절이 §5.3 의 `missing` 목표가 된다. 이후는 A 와 같다.
- 그림 판독 자체는 검증할 수 없다. 그래서 그림 근거(`drawingRef`)는 **감점 근거로 쓰지 못하고 질문 근거로만 쓴다.** "그림에 캐시가 없다" 로 감점하지 않고 "캐시는 어디 두나요?" 라고 묻는다. 점수는 텍스트 답(설명·꼬리질문 답)의 인용으로만 낸다.

**B2 손코딩 (`coding`)**
- 편집기: `<textarea>` 고정폭, `autocomplete/autocorrect/autocapitalize=off`, `spellcheck=false`, Tab 입력만 처리. Monaco·CodeMirror 를 쓰지 않는다 (자동완성·린트가 없어야 한다는 요구사항이고, 번들도 가볍다).
- **정답 판정은 LLM 이 하지 않는다.** 숨은 테스트를 판정 컨테이너에서 돌린 결과(통과 수, 첫 실패 입력·기대값·실제값, 시간 초과)만 본다.
- LLM 은 코드 + 테스트 결과를 보고 trace("입력 [3,1,2] 에서 2번째 반복의 `lo`, `hi` 는?"), 엣지 케이스, 시간·공간 복잡도 질문을 낸다. 복잡도 정답 근거는 카드 `coding.problems[].time/space` 다.
- 대상은 **`selfMade: true` 문제만**이다. 외부 문제(LeetCode 등)는 지문을 옮기지 않으므로(CONTRACT §3.6) 숨은 테스트를 만들 수 없다. 외부 문제 카드는 A 모드로만 쓴다.
- 숨은 테스트 위치 (계약 변경): `content/judge/<cardId>/<problemSlug>_test.py`. 서버가 읽고 API 로 내보내지 않는다 (rubric 과 같은 규칙). 공개 레포라 "숨김" 은 학습 화면에서 안 보인다는 뜻이다. 기존 `pipeline/tests/test_interview_code.py` 가 모범 풀이로 이 테스트를 통과하는지 CI 에서 검사한다.
- **판정 컨테이너** `judge` (compose 새 서비스): Python 3.12 만, `network_mode` 는 server 와만 붙은 `internal: true` 네트워크(외부 출구 없음), `read_only`, `tmpfs /tmp`, `cap_drop: [ALL]`, `no-new-privileges`, `pids_limit: 64`, `mem_limit: 256m`, `cpus: 0.5`, 비루트 사용자. 실행마다 자식 프로세스에 `setrlimit`(CPU 5초, 메모리 256 MB, 파일 크기 1 MB), 벽시계 10초에서 kill. server 에 docker 소켓을 주지 않는다.

### 5.5 C — 발표

- 주제: 면접 카드에서 고른다 (카드가 사실 근거가 된다). 자유 주제도 허용하되 그때는 **내용 정확성 평가를 끈다** (§8 결정 4).
- 시간 관리는 **LLM 이 아니라 코드가 잰다**: 녹음 길이 ÷ 목표(3/5/10분), 전사 글자 수 ÷ 분(한국어 발화 약 350음절/분 기준, INTERVIEW_RESEARCH §3.2 의 판단값). 텍스트 발표는 글자 수로 예상 시간을 계산한다.
- LLM 평가 축: 구조(도입·본론·결론, 결론 먼저), 명확성(용어 정의·예시), 예상 질문 대비(카드 `pitfalls`·`followUps` 중 발표가 건드리지 않은 것), 각 축 1~4 + 전사 인용.
- 청중 질문 3개: 후보는 모델이 내고 서버가 고른다. 발표가 건드리지 않은 카드 `followUps` 1개 이상, 발표에서 약하게 말한 부분(인용) 1개 이상. 카드 주제면 질문마다 근거 필드를 붙인다.

---

## 6. 음성 입력

| 방식 | 장점 | 문제 | 판정 |
|---|---|---|---|
| **OS 키보드 받아쓰기** (iOS·Android 키보드의 마이크) | 코드 0줄, 비용 0, 권한 요청 없음, 어떤 `<textarea>` 에서도 동작, 한국어 품질이 좋다 | 긴 녹음(수 분)에는 중간에 끊긴다 | **A·B 의 음성 입력으로 채택.** 입력란 옆에 "키보드의 🎤 로 말해서 입력할 수 있어요" 안내만 둔다 |
| 브라우저 Web Speech API (`SpeechRecognition`) | 실시간 자막 | Firefox 미지원, iOS Safari 는 `webkitSpeechRecognition` 이 있으나 연속 인식이 불안정하고 침묵에서 끊긴다. Chrome 은 음성을 Google 서버로 보낸다 (개인정보가 §3 과 다른 경로로 나간다) | **기각.** 키보드 받아쓰기와 얻는 것이 같고 변수만 늘어난다 |
| **서버 전사** (`MediaRecorder` → server → `gpt-4o-transcribe`) | 10분 녹음 가능, 결과가 재현 가능하고 저장된다 | 비용(10분 ≈ $0.06), 업로드 크기 | **C 발표에 채택** |

**모바일 제약 (설계에 반영해야 하는 것)**
1. **마이크는 보안 컨텍스트(HTTPS 또는 localhost)에서만 열린다.** 폰에서 `http://192.168.x.x:8090` 으로 들어오면 `getUserMedia` 가 없다. 폰 사용은 **Tailscale Serve(HTTPS)** 같은 인증 프록시가 전제다 (SELF_HOSTING 의 원칙과 같다). HTTP 로 들어오면 녹음 버튼 대신 "녹음은 HTTPS 에서만 됩니다 — 키보드 받아쓰기나 텍스트로 해 주세요" 를 보인다.
2. iOS 는 화면이 꺼지거나 앱이 백그라운드로 가면 녹음이 멈춘다. 녹음 중 Screen Wake Lock 을 잡고, 중단되면 그때까지 녹음분을 보존해 "이어서/그대로 제출" 을 고르게 한다.
3. 코덱이 다르다: iOS `audio/mp4`, Android Chrome `audio/webm`. 서버는 둘 다 받아 MIME 만 확인해 그대로 전달한다 (트랜스코딩 없음).
4. 카메라: `capture="environment"` 로 바로 촬영. 큰 사진(12MP)은 §3 대로 브라우저에서 줄인 뒤 보낸다.

---

## 7. PR 분할·순서·테스트

### 7.1 PR 목록 (앞 PR 이 병합돼야 다음을 연다)

| # | PR | 내용 | 예상 크기 |
|---|---|---|---|
| **A1** | `feat(server)` LLM 기반 | `Config` 키·모델·상한 env, `LlmClient` trait + Anthropic 구현(+목 base URL), 가격표, `llm_usage` 장부·예약·정산, AI 라우트를 토큰 있을 때만 등록, compose·`.env.example`, 키 노출 검사 3종, API.md §8 | ±600 |
| **A2** | `feat(server)` AI 면접관 세션 API | `ai_session`·`ai_turn`·`ai_score` 테이블, `mock_answer.ai_score` 열, `POST /api/ai/sessions`(채점 예약 포함)·`/turns`·`/grade`·`DELETE`, §5.3 선택 규칙·인용 검증(순수 함수), 준비도를 AI 점수 기준으로, Rust 테스트 | ±900 |
| **A3** | `feat(ui)` AI 면접관 화면 | `/interview` 에 "AI 면접관" 모드(대화형 턴, 점수·근거 인용 펼침, 카드 밖 의견 분리, 예산 소진 안내 → 자가평가 모드), 외부 전송 동의, Host 허용 목록 `proxy.ts`, Playwright 모바일 프로젝트, e2e | ±700 |
| **B1** | `feat` 화이트보드 (설계) | 사진·캔버스 업로드, 브라우저 축소·EXIF 제거, 5절 지적 → A 흐름 재사용 | ±600 |
| **B2** | `feat` 손코딩 + 숨은 테스트 | 계약 변경(`content/judge/`, CONTRACT·schema), `judge` 서비스, 실행 API, 편집기, trace 질문 | ±900 (계약 부분은 따로 떼어 `chore(contract)` 로 먼저 낼 수 있다) |
| **C1** | `feat(server)` 발표 평가 | 전사 클라이언트(OpenAI), 오디오 본문 상한, 시간 계산(코드), 발표 루브릭·청중 질문 | ±500 |
| **C2** | `feat(ui)` 발표 화면 | 주제·시간 선택, `MediaRecorder`, Wake Lock, HTTPS 확인, 결과 화면 | ±500 |

캔버스(B1)는 처음에는 펜·지우개·되돌리기만 있는 자체 `<canvas>` 로 한다 (§8 결정 3). 도형·글상자 편집기(Excalidraw, MIT)는 사용해 보고 필요하면 B3 으로 붙인다.

### 7.2 테스트 계획 (요청한 수용 기준 포함)

| 수용 기준 | 어떻게 | 위치 | PR |
|---|---|---|---|
| **꼬리질문이 답에 따라 달라진다 (e2e, LLM 목)** | LLM 목 서버(`tests/e2e/llm-mock.ts`, Messages API 응답 모양)를 `STUDY_LLM_BASE_URL` 로 연결. 목은 `<answer>` 안에 기준 키워드가 있으면 `covered` 로 판정한다. 같은 카드에 답 X(c3 키워드 없음)와 답 Y(c1 키워드 없음)를 넣으면 첫 꼬리질문이 각각 c3·c1 을 겨냥함을 단언하고, 함정 문구를 넣은 답 Z 는 함정 질문이 먼저 나옴을 단언. **실제 SDK 직렬화·서버 선택 규칙·UI 를 다 지난다** | `tests/e2e/ai-interviewer.spec.ts` + `server/src/ai/interviewer.rs` 단위 테스트(같은 표를 LLM 없이) | A2·A3 |
| **채점 근거가 카드 필드를 인용한다** | ① 단위: 목 판정의 `basis.quote` 를 한 글자 바꾸면 그 항목 0점·`uncited`, 허용 목록 밖 `field` 거부, `answerQuote` 가 답에 없으면 0점, 카드 밖 감점은 점수 불변. ② e2e: 화면의 각 근거 칩이 카드 필드 이름과 인용을 보이고, 인용 문자열이 공개된 카드 본문 안에 실제로 있음을 DOM 으로 확인 | `server/tests/ai.rs`, e2e | A2·A3 |
| **API 키가 클라이언트 번들에 없다** | §1.3 의 카나리아 빌드·compose 검사·`Debug` 가림 | `tests/unit/no-llm-key-in-bundle.test.ts`, `server/src/config.rs` | A1 |
| **Playwright 모바일 뷰포트에서 A·B·C 사용 가능** | `playwright.config.ts` 에 `mobile` 프로젝트(`devices["iPhone 15"]`, `devices["Pixel 7"]`) 추가. A: 답 입력 → 꼬리질문 → 채점 표시. B: `setInputFiles` 로 사진 업로드 → 지적 표시, 손코딩 제출 → 테스트 결과. C: 텍스트 발표 경로(녹음은 헤드리스에서 가짜 마이크 `--use-fake-device-for-media-stream`, Chromium 한정). 모두 375px 가로 스크롤 없음(기존 `expectNoOverflow`) | `tests/e2e/ai-*.spec.ts` | A3·B1·B2·C2 |
| 예산 상한 | 일·월·요청당 경계(정확히 상한, 1마이크로달러 초과), 세션 시작 때 채점 예약, 실패 시 절반 잔류, 날짜 경계(`STUDY_UTC_OFFSET`) | `server/src/ai/budget.rs` 단위 | A1 |
| 남용 | 토큰 없으면 `/api/ai/*` 404, 본문 상한 413, 동시 호출 1개, Host 허용 목록 밖 400 | Rust 통합 + e2e | A1·A3 |
| 판정 격리 | 무한 루프 → 시간 초과, `socket` 연결 시도 실패, 큰 파일 쓰기 실패, fork 폭탄 차단 | `judge` 통합 테스트 | B2 |
| 채점 품질 | GRADER §4 평가 세트(132건)를 A 의 최종 채점에 그대로 돌린다. 합격선도 같다. **실제 모델 호출 비용이 드니 실행 전 승인** | `lib/grader/eval/` | A2 뒤 |

---

## 8. 오너 결정이 필요한 것 (각각 추천 1개)

| # | 결정 | 추천 | 이유 |
|---|---|---|---|
| 1 | 준비도를 AI 점수 기준으로 바꿀 때 지금까지의 자가평가 기록 | **세지 않는다.** 자가평가는 `mock_answer.self_score` 에 남고 FSRS 에만 쓰인다. 준비도는 AI 점수가 있는 답만 센다 (영역마다 0부터 다시) | 요구사항의 취지. 섞으면 "AI 기준 준비도" 가 거짓이 된다 |
| 2 | 호출 경로 (GRADER D7 의 AI Gateway) | **폐기하고 Rust 서버에서 Anthropic·OpenAI 를 직접 부른다** | 자가 호스팅이라 Gateway 는 홉만 늘린다. 교체는 `LlmClient` trait 로 한다. GRADER·ARCHITECTURE 의 해당 줄을 A1 에서 고친다 |
| 3 | 화이트보드 캔버스 | **B1 은 사진 업로드 + 최소 펜 캔버스(자체 구현).** Excalidraw 는 써 본 뒤 B3 | 폰에서는 종이 사진이 가장 현실적이다. Excalidraw 는 무겁고(지연 로드해도 큰 청크) 1차 가치가 불확실하다 |
| 4 | 발표 주제 범위 | **면접 카드에서 고르기 + 자유 주제(내용 정확성 평가 끔)** | 카드 주제만 사실 근거가 있다. 자유 주제에서 사실을 채점하면 "카드에 없는 사실로 가감점 금지" 를 어긴다 |
| 5 | 원본 이미지·오디오 보관 | **보관하지 않는다** (전사·그림 요약 텍스트만 저장) | 재채점에 원본이 필요 없다. 목소리·사진은 민감하고 볼륨 백업에 섞인다 |
| 6 | 예산 기본값과 제공자 쪽 한도 | **일 $3, 월 $30, 요청당 $0.25.** 오너가 Anthropic 콘솔·OpenAI 프로젝트에 **월 $40** 사용 한도를 직접 건다 | §2.2 의 많이 쓰는 날 ≈ $2.3. 제공자 한도는 코드 장부가 틀렸을 때의 2차 방어선이다 |
| 7 | AI 기능에서 `STUDY_API_TOKEN` 필수화 | **필수로 한다** (없으면 AI 라우트 미등록) | server 포트에 닿는 누구나 키 없이 과금시키는 경로를 없앤다. 기존 기능에는 영향이 없다 |
| 8 | 손코딩 언어 | **Python 만** | 기존 카드 코드와 `pipeline/tests` 검증이 Python 이다. 언어를 늘리면 판정 컨테이너 격리 면적이 같이 는다 |
| 9 | 턴 호출 모델을 Haiku 5.5 로 내릴지 | **평가 세트 결과가 나올 때까지 Sonnet 5.5 단일** | 세션당 $0.15 차이다. 꼬리질문 품질이 이 기능의 핵심이라 측정 전에 내리지 않는다 |
| 10 | 외부 AI 전송 고지 | **AI 모드 첫 실행 때 1회 동의** | 혼자 쓰는 앱이라 약관은 과하다. 답이 외부로 나간다는 사실만 분명히 한다 |

## 9. 공용 파일 변경 (CONTRACT §1 기준)

| 파일 | 소유 | 변경 | PR |
|---|---|---|---|
| `docs/CONTRACT.md` §4 | 공용 | AI 세션·턴·점수 타입, `GradeResult` 에 `basis` 추가 | A2 |
| `content/schema.json`, `docs/CONTRACT.md` §3.6 | 공용 | `content/judge/` 숨은 테스트 규칙 | B2 |
| `docker-compose.yml`, `.env.example` | 공용(설정) | server 에 키·상한 env, server `mem_limit` 128m → 256m(미디어 버퍼), `judge` 서비스·내부 네트워크. **web 에는 키를 넣지 않는다** | A1·B2 |
| `next.config.ts` | AG | Server Action `bodySizeLimit` 을 이미지·오디오용으로 올림(기본 1 MB, 12 MB 로) | B1·C2 |
| `playwright.config.ts` | AG | 모바일 프로젝트 추가 | A3 |
| `components/ui/*`, `components/common/*` | AG | **바꾸지 않는다.** 새 컴포넌트는 `components/interview/` 아래 | – |
| `components/layout/app-header.tsx` | AG | 바꾸지 않는다 (기존 "모의면접" 메뉴 안의 모드로 넣는다) | – |

AG 소유 파일은 INTERVIEW_RESEARCH §4 결정 9(#24·#89 선례: CC 작성 → Codex 대행 검토 → AG 사후 확인)를 따른다. 카드 파일(`content/questions/`, 진행 중인 `feat/interview-*`)과 정처기 파일은 건드리지 않는다. 숨은 테스트(`content/judge/`)는 새 경로라 카드 파일과 겹치지 않는다.

## 10. 출처

- Anthropic 모델·가격·구조화 출력·캐시 최소 길이·Rust SDK: claude-api 스킬 (모델표 2026-11-03 캐시). 가격 페이지 <https://platform.claude.com/docs/en/about-claude/pricing>
- 이미지 토큰 계산: <https://platform.claude.com/docs/en/build-with-claude/vision-coordinates>, <https://platform.claude.com/docs/en/vision>
- OpenAI 전사: <https://developers.openai.com/api/docs/models/gpt-4o-transcribe>, <https://developers.openai.com/api/docs/models/gpt-4o-mini-transcribe> (분당 단가는 제3자 환산이라 확인 필요)
- 이 레포: `docs/GRADER.md`(D2·D3·D5·D6·D7, §4 평가 세트), `docs/API.md` §4.5·§6, `docs/SELF_HOSTING.md` 인증 경고, `docs/ARCHITECTURE.md` 인증 행, `docs/INTERVIEW_RESEARCH.md` §3.3·§4, `server/src/grader.rs`, `server/src/config.rs`, `docker-compose.yml`
