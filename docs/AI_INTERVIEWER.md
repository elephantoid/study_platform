# AI 면접관 · 화이트보드 · 발표 연습 — 1단계 설계 메모 (개정 2: 비용 $0)

2027-01-01. 오너 요청 (Atlas 경유). **설계만 있다. 기능 코드는 없다.** 이 브랜치(`feat/ai-interviewer`)는 병합 전인 F5(#100, `feat/interview-mock-ui`) 위에 있다.

## 개정 이력

| 판 | 바뀐 것 |
|---|---|
| 1 (`95f6703`) | Anthropic Sonnet 5.5 + OpenAI 전사 유료 API, 예산 장부(선예약·사후정산) |
| **2 (이 판)** | **오너 결정 6 변경: "비용 $0"** (item 111). 유료 API 호출을 전부 뺐다. 텍스트·이미지는 **이 Mac 의 Ollama 로컬 모델**, 음성은 **로컬 whisper.cpp**. 예산 장부는 **"외부 호출 0 보장" 검사**로 바꿨다. 후보 모델을 이 기계에서 직접 재서 골랐다(§1). 바뀐 절에는 **[개정]** 표시를 달았다 |

오너 확정(item 111): 결정 1~5, 7~10 은 1판 추천대로 확정됐다. 이번 개정으로 **2·6·7·9·10 의 내용이 바뀐다** (§8 표의 "영향" 열). 바뀐 것은 다시 승인받는다.

## 0. 결론 [개정]

| 항목 | 추천 | 한 줄 이유 |
|---|---|---|
| 텍스트 면접관·채점 | **`gemma4:12b` (Ollama, 로컬)**. 턴 호출은 thinking 끔, 최종 채점은 켬 | 시험한 3개 중 유일하게 두 답의 빈 곳을 모두 맞혔고, 턴당 8~19초 (§1.2) |
| 화이트보드 이미지 | **같은 `gemma4:12b`** (비전 내장) | 상자 8/8·화살표 7/7 을 읽었다. 모델 하나만 메모리에 올린다 (8 GB) |
| 발표 음성 | **whisper.cpp `whisper-server` + `large-v3-turbo` q5_0** (Metal) | 10분 한국어를 18.5초에 전사. HTTP 서버가 기본 제공돼 Ollama 와 같은 방식으로 붙는다 |
| A·B 음성 입력 | **휴대폰 키보드 받아쓰기** (1판 그대로) | 코드 0줄, 비용 0 |
| 비용 통제 | 예산 장부 **삭제**. 대신 **외부 호출 0 보장**: 설정·의존성·코드 세 층에서 유료 엔드포인트를 막고 CI 가 검사 | 돈이 나갈 경로 자체를 없앤다 |
| 구독 CLI(Claude Code·Codex·Gemini CLI)로 앱 구동 | **추천하지 않는다** (평가만, §1.5) | 세 곳 모두 공식 문서가 이 용도를 허용하지 않거나 API 키를 요구한다 |
| 실행 위치 | Ollama·whisper-server 는 **호스트(macOS)에서 직접** 실행, server 컨테이너가 루프백으로 부른다 | macOS Docker 는 GPU(Metal)를 못 쓴다. 컨테이너 안 CPU 추론은 수십 배 느리다 |
| PR | A1 → A2 → A3 → B1 → B2 → C1 → C2 (7개 유지, 내용 조정 §7) | A1 이 "예산" 에서 "로컬 연결 + 외부 호출 0 보장" 으로 바뀐다 |

---

## 1. 로컬 모델 선택 [개정]

### 1.1 이 기계

Apple **M5 Pro, 통합 메모리 24 GB**, macOS 27.0.1, 디스크 여유 387 GB. 설치돼 있던 것: Ollama 0.32.5 (`qwen3:8b`, `qwen3:14b` 등), MLX 0.32.0 (Homebrew), ffmpeg 8.1. 이번에 받은 것: `gemma4:12b`(8.0 GB), `qwen3-vl:8b`(약 5 GB), whisper.cpp 1.9.6 (Homebrew), `ggml-large-v3-turbo-q5_0.bin`(547 MB), Silero VAD(0.9 MB). 전부 무료 다운로드다.

메모리 예산: 모델 8 GB + web·server 컨테이너(≤ 0.8 GB) + whisper 0.6 GB + 브라우저·OS. 24 GB 에서 여유가 있다. **`qwen3:14b`(9.3 GB)와 `gemma4:12b` 를 동시에 올리지 않는다** (Ollama 기본은 5분 뒤 내린다).

### 1.2 텍스트: 꼬리질문 턴 실측

**방법** (재현: 부록). 카드 `io-sd-c01`(요구사항·추정, rubric c1~c3) 전체 + 일부러 빈 곳을 만든 답 2개를 주고, 기준별 `covered/partial/missing` + 답 그대로 인용 + 빈 곳을 찌르는 꼬리질문 2개를 Ollama `format`(JSON 스키마)으로 받았다. `temperature 0`, `num_ctx 8192`.
- 답 X: 수치를 추정만 하고 설계 선택에 연결하지 않음 → **정답: c3 가 빈 곳**
- 답 Y: 비기능 요구사항을 따로 정리하지 않음 → **정답: c1 이 빈 곳**

| 모델 | 답 X 판정 (c3) | 답 Y 판정 (c1) | 인용이 답의 부분문자열 | 턴 시간 (X / Y) | 출력 속도 | 판정 |
|---|---|---|---|---|---|---|
| **`gemma4:12b`** (thinking 끔) | **missing ✓** | **missing ✓** | 모두 ✓ | 19.4 s / 7.6 s | 38 tok/s | **추천** |
| `qwen3:8b` (thinking 끔) | partial (대체로 맞음) | **missing ✓** | 모두 ✓ | 17.2 s / 7.0 s | 39 tok/s | 차선. Y 에서 이미 한 c2(가정 확인)를 빈 곳으로 잘못 찌름 |
| `qwen3:14b` (thinking 끔) | partial | **covered ✗** (빠진 것을 있다고 봄) | 모두 ✓ | 24.8 s / 15.9 s | 24 tok/s | 기각. 더 크고 느린데 핵심 판정을 틀림 |
| `qwen3:14b` (thinking 켬) | missing ✓ | partial | 모두 ✓ | 21.7 s / 29.1 s | 25 tok/s | 느림 |

- 첫 호출 X 는 모델 적재가 들어가 느리다. 두 번째 호출 Y 는 카드 접두부가 같아 **프롬프트 처리가 840 → 7,371 tok/s** 로 빨라졌다 (llama.cpp 의 접두부 KV 재사용). 그래서 §5.2 의 "카드를 앞에, 답을 뒤에" 순서가 로컬에서도 속도에 그대로 효과가 있다.
- `gemma4:12b` 의 꼬리질문 예: "추정한 QPS나 저장량 수치가 구체적으로 어떤 설계 선택(예: 샤딩, 캐시 도입 등)의 근거가 되는지 설명해 주시겠어요?" / "규모 추정 외에 기능 요구사항과 비기능 요구사항(지연, 가용성 등)은 어떻게 정리하실 계획인가요?" 한국어는 자연스럽고 빈 곳을 정확히 찌른다.
- **표본이 작다** (카드 1장 × 답 2개). 모델 확정은 A2 에서 GRADER §4 평가 세트(132건)로 한다. 로컬이라 **평가 비용이 0** 이므로 1판과 달리 승인 없이 돌릴 수 있다.

### 1.3 이미지: 화이트보드 판독 실측

그림: 상자 8개(클라이언트·로드밸런서·API 서버 x4·Redis 캐시·DB 주 서버·읽기 복제본 x2·Kafka 큐·워커), 화살표 7개, 빨간 손글씨 느낌의 메모 3줄(DAU·QPS·"쓰기 폭주는 큐로 흡수"). 깨끗한 PNG 와, 4° 회전·블러·노이즈·저대비로 **휴대폰 사진처럼 망가뜨린 JPEG** 두 가지로 쟀다.

| 모델 · 모드 | 사진판: 상자 | 화살표 (틀린 것) | 수치 메모 | 시간 | 판정 |
|---|---|---|---|---|---|
| **`gemma4:12b` thinking 켬** | **8/8** | **7/7 (0)** | ✓ | 69~106 s | 채점·지적용. 한 번만 부른다 |
| `gemma4:12b` thinking 끔 | 8/8 | 6/7 (2) | ✓, 단 "쓰기 쪽주는 큐로 흩수" 오독 | 10.4 s | 빠른 미리보기용 |
| `qwen3-vl:8b` thinking 켬 | 7/8 ("워커" → "위커") | 6/7 (1) | ✓ | 44.3 s | 기각 (모델을 하나 더 올려야 하고 정확도도 낮다). thinking 끔은 빈 응답 |

- **실제 손글씨는 재지 않았다.** 인쇄 글꼴 + 인공 열화는 낙관적인 조건이다. 한글 손글씨는 더 나쁠 것으로 본다. 그래서 1판 §5.4 규칙(그림 판독은 **질문 근거로만**, 감점 근거로 쓰지 않는다)을 그대로 두고, 판독 결과(`drawingSummary`)를 화면에 먼저 보여 오너가 고치게 한다.
- 이미지 평가를 빼고 텍스트 설명만으로 평가하는 축소안도 검토했다. **기각**: 판독이 이 정도면 이미지 경로의 가치가 크고, 축소안은 "설명 입력란" 만 남기면 되므로 B1 안에서 이미지 실패 시 대체 경로로 둔다 (§5.4).

### 1.4 음성: 발표 전사 실측

macOS 한국어 음성(`say -v Yuna`)으로 만든 43초 발표문과, 그것을 14번 이은 10분 파일로 쟀다.

| 도구 · 설정 | 43초 CER | 10분 전사 시간 | 비고 |
|---|---|---|---|
| **whisper.cpp 1.9.6 `large-v3-turbo-q5_0`, 타임스탬프 출력** | **1.7%** | **18.5 s** (약 33배속) | 문장 14/14 보존. 틀린 것은 대부분 "백 배"→"100배" 같은 숫자 표기 정규화 |
| 같은 모델, `-nt`(타임스탬프 끔) | 9.3% | 14.9 s | **30초 창 경계의 한 문장을 매번 통째로 빠뜨렸다.** VAD 를 켜도 같았다. 이 모드는 쓰지 않는다 |
| mlx-whisper | 재지 않음 | – | 서버가 없어 Python 래퍼를 새로 써야 한다. 외부 비교글은 whisper.cpp 보다 약 2배 빠르다고 하나(영어, 1회 측정) 이미 33배속이라 이득이 작다 |

- 추천: `whisper-server --host 127.0.0.1 --port 8178 -l ko --convert --request-path /<STUDY_STT_PATH_SECRET>` (ffmpeg 로 iOS `audio/mp4`·Chrome `audio/webm` 을 변환, 비밀 경로는 §4 T3). 응답의 **세그먼트 타임스탬프**를 버리지 않고 §5.5 시간 관리 계산(발화 속도·긴 침묵)에 쓴다.
- 기각한 대안: 전사를 server 컨테이너 안 CPU 로 돌리기. 호스트 서비스가 하나 줄지만 실측 CPU 4스레드(`-ng -t 4`)가 43초에 17.7초(약 2.4배속)라 10분 발표에 약 4분을 기다린다. Metal 은 18.5초다.
- TTS 음성은 또박또박하다. 실제 발표(추임새, "Kafka"·"QPS" 같은 영어 섞기, 잡음)에서는 CER 이 오를 것이다.

### 1.5 구독 CLI 로 앱을 돌리는 안 (평가만, 추천하지 않음)

"이미 내는 구독료 안에서" 라는 의미로 $0 에 가깝지만, 세 곳 모두 공식 문서가 이 용도를 막거나 API 키를 요구한다 (2027-01-01 열람).

| CLI | 공식 문서 문구 | 판정 |
|---|---|---|
| Claude Code (`claude -p`) | "should use API key authentication through Claude Console or a supported cloud provider" (제품·서비스를 만드는 개발자 대상). "Advertised usage limits for Pro, Max, and Ultra plans assume ordinary, individual usage". `claude -p` 는 "still draw from your subscription limits" ([legal-and-compliance](https://code.claude.com/docs/en/legal-and-compliance), [Agent SDK with your plan](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)) | 본인 전용 앱이 명시적으로 금지되지는 않지만, 앱 백엔드는 "제품" 쪽 문구에 가깝고 개발 작업과 같은 쿼터를 깎아 먹는다 |
| Codex (`codex exec`) | 자동화 인증 문서: "The right way to authenticate automation is with an API key." ChatGPT 로그인 자동화는 "trusted private infrastructure" 의 고급 경로. 사용 한도는 5시간·주간 창 ([auth](https://learn.chatgpt.com/docs/auth), [Codex with ChatGPT plan](https://help.openai.com/en/articles/11369540-using-codex-with-your-chatgpt-plan)) | 서버 백엔드 사용은 문서에 없다. 권장 경로는 유료 API 키 |
| Gemini CLI | "Directly accessing the services powering Gemini CLI ... using third-party software, tools, or services ... is a violation" 이고 "grounds for suspension or termination". 개인 계정 하루 1,000 요청. 배너: "Gemini CLI was replaced by Antigravity CLI on June 18th, 2026" ([ToS](https://geminicli.com/docs/resources/tos-privacy), [quota](https://geminicli.com/docs/resources/quota-and-pricing)) | 계정 정지 위험이 명시돼 있다 |

공통 문제: ① 약관 위험이 있고, ② 오너가 개발(Claude Code·Codex 리뷰)에 쓰는 **같은 쿼터**를 연습 세션이 깎는다 (`agy-gemini` 주간 한도 문제가 이미 있었다), ③ CLI 한 번 기동에 수 초가 들고 구조화 출력·이미지 입력 제어가 약하다, ④ 한도가 차면 앱이 멈춘다. 로컬 모델로 품질이 모자랄 때의 대안으로만 기록한다.

---

## 2. 비용과 자원 [개정]

### 2.1 비용

**API 비용 $0.** 남는 것은 전기료(추론 중 Mac 소비전력 증가)와 디스크 약 9 GB 다. 유료 제공자 키를 쓰지 않으므로 1판의 예산 장부·선예약·사후정산·`STUDY_LLM_*_USD` env 는 **전부 삭제**한다.

### 2.2 세션당 시간 (실측 기반 추정)

| 모드 | 호출 | 예상 시간 |
|---|---|---|
| **A** 꼬리질문 4회 + 채점 | 턴 4 (thinking 끔, 8~19 s) + 채점 1 (thinking 켬, 약 60~100 s 로 추정) | 답 작성 시간 외 **약 2~3분** |
| **B-설계** 사진 판독 + 턴 4 + 채점 | 판독 1 (thinking 켬 70~106 s; 미리보기는 thinking 끔 10 s) + A 와 같음 | 약 3~4분 |
| **B-코딩** 숨은 테스트 + 턴 4 + 채점 | 테스트 실행 수 초 + A 와 같음 | 약 2~3분 |
| **C** 10분 발표 | 전사 18.5 s + 평가 1 (thinking 켬) | 약 1.5~2분 |

채점을 기다리는 동안 화면은 "채점 중 (로컬 모델, 약 1분)" 과 진행 표시를 보인다. 턴 응답은 스트리밍하지 않는다 (구조화 출력이라 완성본만 쓸모가 있다).

### 2.3 자원 상한 (예산 장부를 대신한다)

돈은 안 나가도 GPU 를 오래 붙잡으면 Mac 이 느려진다. 그래서 상한은 **시간과 동시성**에 건다.

| 상한 | 값 | 넘으면 |
|---|---|---|
| 동시 LLM 호출 | 1 (서버 세마포어) | 대기열 1개, 그 이상은 `429 AI_BUSY` |
| 호출당 시간 | 턴 60 s, 채점·판독 180 s, 전사 120 s | 취소하고 `504 AI_TIMEOUT`. 점수를 만들지 않는다 |
| 출력 토큰 | 턴 `num_predict` 2,048, 채점 4,096. 턴 스키마 배열에 `maxItems`(기준 수·함정 수·후보 4) | 잘린 턴은 다시 부르지 않고 모델 주장 없이 코드가 다음 질문을 고른다(카드 꼬리질문 → probeKo). 잘린 채점은 502 |
| 본문 크기 | 텍스트 답 8 KiB, 이미지 2 MiB, 오디오 12 MiB | `413` |
| 세션당 | 턴 4, 이미지 3장, 발표 10분 30초 | `409` |

모델 서버가 꺼져 있거나 모델이 없으면 `503 AI_UNAVAILABLE` 이고, 화면은 **F5 자가평가 모드**로 그대로 진행한다 (1판의 예산 소진 동작과 같은 자리).

---

## 3. 데이터 흐름·저장·개인정보 [개정]

```
브라우저 ──Server Action──▶ web 컨테이너 ──Bearer STUDY_API_TOKEN──▶ server 컨테이너
                                                                      │ 카드 필드로 프롬프트 조립 (rubric 은 서버에만)
                                                                      ├──▶ http://host.docker.internal:11434  Ollama (호스트, 127.0.0.1)
                                                                      └──▶ http://host.docker.internal:8178   whisper-server (호스트, 127.0.0.1)
                                                                      ▼
                                          응답 검증(스키마·인용 부분문자열) → 서버 합산 → SQLite → web
```

- **답·전사·이미지가 이 Mac 밖으로 나가지 않는다.** 1판 §3.2(제3자 전송·보존 설정 확인)는 필요 없어졌다. 그래서 "OpenAI·Anthropic 데이터 보관 설정 확인" 미확인 항목도 **대상이 사라졌다**.
- Ollama·whisper-server 는 기본값대로 **127.0.0.1 에만** 바인딩한다. `OLLAMA_HOST=0.0.0.0` 을 쓰지 않는다. **[A1 실측]** Rancher Desktop 의 기본 `host.docker.internal`(`192.168.5.2`)은 호스트 `127.0.0.1` 의 Ollama·whisper-server 에 닿는다. 반대로 `extra_hosts: host.docker.internal:host-gateway` 를 넣으면 VM 브리지(`172.17.0.1`)로 바뀌어 **닿지 않는다**(Connection refused). 그래서 A1 은 §7 계획과 달리 `extra_hosts` 를 넣지 않는다. Linux Docker Engine 에서는 server 를 호스트에서 직접 띄운다(`make server-run`).
- 저장 정책은 1판 §3.1 그대로다: 답·꼬리질문·전사·점수·인용은 SQLite 에 무기한(세션 삭제 API 제공), **원본 이미지·오디오는 저장하지 않는다**, 이미지는 브라우저에서 긴 변 1568px JPEG 로 재인코딩해 EXIF 를 지운다.
- 공개 레포다. 평가 세트·fixture 에는 합성 답안만 쓴다 (GRADER R4).

---

## 4. 인증 없는 앱에서의 남용 방지 [개정]

확인한 사실은 1판과 같다: 로그인 없음(주인 결정 2026-12-01), 포트는 기본 127.0.0.1, `STUDY_API_TOKEN` 은 선택이고 server 직접 접근만 막는다 (API.md §4.5). **바뀐 점: 남용의 결과가 "돈" 에서 "GPU 점유·기록 조작" 으로 바뀐다.** 위험은 줄었지만 대책 대부분은 그대로 싸다.

| # | 공격자·경로 | 결과 | 최소 대책 |
|---|---|---|---|
| T1 | 포트를 잘못 연 LAN·인터넷 방문자 | 기록 조작, GPU 점유 | 기존 원칙(127.0.0.1 + 인증 프록시). §2.3 자원 상한 |
| T2 | DNS rebinding (악성 사이트가 자기 도메인을 127.0.0.1 로) | 같음 | **web Host 허용 목록** (1판과 같음, A3) |
| T3 | 악성 사이트가 브라우저로 **Ollama(11434)·whisper-server(8178)를 직접** 호출 | GPU 점유 (둘 다 상태가 없어 저장된 답은 새지 않는다) | **실측**: Ollama 는 다른 Origin 의 preflight 에 `403` 을 준다 → `OLLAMA_ORIGINS` 를 넓히지 않으면 된다. **whisper-server 는 `Access-Control-Allow-Origin: *` 를 준다** → 아무 사이트나 전사를 공짜 연산으로 쓸 수 있다. 대책: `--request-path /<STUDY_STT_PATH_SECRET>` 로 비밀 경로를 건다(32자 난수, 실측: 비밀 없는 `/inference` 는 `404`). 둘 다 루프백 바인딩 유지 |
| T4 | server 포트 직접 호출 | GPU 점유 | AI 라우트는 `STUDY_API_TOKEN` 이 있을 때만 등록 (결정 7 유지, 근거가 "과금" 에서 "자원" 으로 바뀜) |
| T5 | 큰 입력 | OOM·장시간 점유 | §2.3 |
| T6 | 답 안의 프롬프트 주입 | 점수 조작 (본인 손해) | 서버 합산 + 인용 검증 (§5). 로컬 모델은 주입에 더 약할 수 있으므로 평가 세트 주입 유형 pass 0% 를 A2 합격 조건으로 둔다 |
| T7 | **유료 호출 유입** (누가 설정을 바꾸거나 의존성이 바뀜) | 비용 발생 | §4.1 |
| T8 | 손코딩 실행 탈출 (B2) | 호스트 장악 | 1판 §5.4 판정 컨테이너 격리 그대로 |

### 4.1 외부 호출 0 보장 (1판 예산 장부를 대신한다)

세 층에서 막고, 각 층마다 실패하는 테스트를 둔다.

| 층 | 규칙 | 테스트 (실패 = CI 빨강) |
|---|---|---|
| 설정 | `STUDY_LLM_URL`·`STUDY_STT_URL` 의 호스트는 `127.0.0.1`·`localhost`·`::1`·`host.docker.internal` 만 허용. 그 밖이면 **기동 실패**. 스킴은 `http` 만 (원격 TLS 엔드포인트를 원천 차단) | `config.rs` 단위: `https://api.anthropic.com`, `https://api.openai.com/v1`, `http://10.0.0.5:11434`, `http://ollama.com` 모두 거부 |
| 모델 | 모델 이름이 `cloud` 를 포함하거나(Ollama 의 클라우드 모델 태그는 ollama.com 으로 추론을 넘긴다. 태그 규칙은 A1 에서 `/api/show` 응답으로 다시 확인) 기동 때 `GET /api/tags` 목록에 없으면 AI 기능을 끈다 | 가짜 Ollama(테스트 서버)로 `gpt-oss:120b-cloud`·목록에 없는 모델 거부 확인 |
| 의존성·코드 | server 는 `reqwest` 만 쓰고 제공자 SDK 를 넣지 않는다. web 은 LLM 을 부르지 않는다 | `tests/unit/no-paid-ai.test.ts`: `server/Cargo.lock`·`package-lock.json` 에 `anthropic`·`async-openai`·`openai`·`@anthropic-ai/sdk`·`@google/genai`·`ai`(AI SDK) 가 없음. `server/src`·`app`·`lib`·`components` 에 `api.anthropic.com`·`api.openai.com`·`generativelanguage.googleapis.com`·`aiplatform.googleapis.com`·`ai-gateway.vercel.sh` 문자열이 없음. `ANTHROPIC_API_KEY`·`OPENAI_API_KEY`·`GEMINI_API_KEY` 를 읽는 코드가 없음 |
| 실행 중 | AI 호출은 설정에서 검증한 URL 로만 만든다 (요청마다 URL 을 받지 않는다) | e2e 는 가짜 Ollama 로 돈다. 가짜 서버가 받은 요청의 Host 가 루프백인지 단언 |

---

## 5. 프롬프트 구조·근거 인용·환각 방지

원칙은 **1판 그대로**다 (모델은 판정만·점수는 코드, 근거는 카드 필드뿐, `answerQuote`·`basis.quote` 부분문자열 검사, 카드 밖 의견은 점수 미반영, 답은 `<answer>` 안의 데이터). 로컬 모델이라 바뀌는 점만 적는다. **[개정]**

- **구조화 출력**: Ollama `format` 에 JSON 스키마를 넣는다. 그래도 서버가 스키마를 다시 검증하고, 실패하면 **한 번만** 재시도한 뒤 `AI_UNAVAILABLE` 이다. 실측에서 `qwen3-vl:8b` 는 thinking 끔 + `format` 조합에서 빈 응답을 냈다. 모델을 바꿀 때 이 조합을 반드시 다시 확인한다.
- **thinking**: `gemma4` 는 thinking 이 기본으로 켜진다. 켜 둔 채 `format` 없이 부르면 출력 7,289 토큰·205초가 나왔다. 턴 호출은 `think: false` 를 명시하고, 채점·판독만 켠다.
- **재현성**: 로컬은 `temperature 0` + `seed` 를 줄 수 있다. 그래도 결과 저장(GRADER D6, `(cardId, rubricHash, transcriptHash, model)`)을 유지한다. 모델 파일이 바뀌면(`ollama pull`) 같은 입력도 점수가 달라질 수 있으므로 키에 **모델 digest**(`/api/tags` 의 `digest`)를 넣는다.
- **캐시**: 유료 API 의 `cache_control` 대신 llama.cpp 접두부 KV 재사용이 같은 순서(① system → ② 카드 → ③ 대화)에서 저절로 작동한다 (§1.2 의 7,371 tok/s). `num_ctx` 는 16,384 로 명시한다 (설계 카드 + 35분 답 + 꼬리질문 4회가 8k 를 넘을 수 있다).
- **A 꼬리질문 선택 규칙**(후보는 모델, 선택은 코드), **4축 루브릭과 근거 필드 표**, **B 의 5절 판정·판독은 질문 근거로만**, **B2 정답은 숨은 테스트**, **C 시간 관리는 코드가 잰다**: 1판 §5.3~§5.5 그대로다. C 는 whisper 세그먼트 타임스탬프로 분당 음절 수와 3초 넘는 침묵 횟수를 코드로 센다.

### 5.4 B 보충: 이미지 실패 시 텍스트 경로 [개정]

판독(`drawingSummary`)을 보여 준 뒤 오너가 "다르게 읽었다" 를 누르면 그 요약을 고쳐 쓸 수 있고, 이후 턴은 **고친 텍스트만** 근거로 쓴다. 사진 없이 설명만 적는 경로도 같은 화면에 둔다. 그래서 비전 품질이 나빠도 B1 기능은 남는다.

---

## 6. 음성 입력

1판 그대로다 (A·B 는 키보드 받아쓰기, C 는 서버 전사, 브라우저 Web Speech 기각, 마이크는 HTTPS·localhost 에서만, iOS 백그라운드 중단·Wake Lock, 코덱 차이). 바뀐 것: 서버 전사의 대상이 OpenAI 에서 **호스트의 whisper-server** 로 바뀌고, 코덱 변환은 whisper-server `--convert`(ffmpeg)가 한다. **[개정]**

---

## 7. PR 분할·순서·테스트 [개정]

| # | PR | 내용 | 예상 크기 |
|---|---|---|---|
| **A1** | `feat(server)` 로컬 AI 연결 | `Config`: `STUDY_LLM_URL`(기본 `http://127.0.0.1:11434`)·`STUDY_LLM_MODEL`(기본 `gemma4:12b`)·`STUDY_STT_URL`(기본 `http://127.0.0.1:8178`)·`STUDY_STT_PATH_SECRET`(비밀값, `Debug` 가림), 루프백 허용 목록, `reqwest` 기반 Ollama 클라이언트(`/api/chat` + `format` + `think`), 기동 때 `/api/tags` 로 모델·digest 확인, 클라우드 모델 차단, 세마포어·시간 제한, AI 라우트는 토큰 있을 때만, **외부 호출 0 보장 테스트 4종**(§4.1), SELF_HOSTING 에 호스트 서비스 안내(`brew services start ollama`, whisper-server launchd), compose 의 server 에 AI env·`mem_limit` 256m (~~`extra_hosts`~~ — §3 A1 실측으로 뺌) | ±450 |
| **A2** | `feat(server)` AI 면접관 세션 API | 1판과 같음 (세션·턴·점수 테이블, `mock_answer.ai_score`, 선택 규칙, 인용 검증, 준비도 AI 점수 기준). 추가: **GRADER 평가 세트를 로컬 모델로 실행**해 `gemma4:12b` 대 `qwen3:8b` 를 고르고 결과를 PR 에 붙인다 | ±850 |
| **A3** | `feat(ui)` AI 면접관 화면 | 1판과 같음. 외부 전송 동의 화면은 **빼고**, 대신 "로컬 모델 채점 — 참고용 한계" 안내를 첫 실행 때 1회. **구현 메모**: 화면은 `/interview/ai/[cardId]`(모의면접 문항에서 새 탭 링크, `?mock=` 로 세션에 묶음). 모의면접 자가평가 칸에 AI 점수를 자동으로 채우는 연결(`aiSessionId`)은 준비도 반영(결정 11)과 함께 켠다 — 지금은 API 만 있다. Host 허용 목록은 `STUDY_ALLOWED_HOSTS` 로 넓히고, k8s 프로브는 `Host: localhost` 를 보낸다 | ±650 |
| **B1** | `feat` 화이트보드 (설계) | 1판 + §5.4 의 판독 수정·텍스트 경로. **구현 메모**: AI 면접관 화면의 "화이트보드로 답하기" (사진·직접 그리기·설명만). 사진은 브라우저에서 다시 인코딩해(위치 정보 제거, 긴 변 1600px 이하) `POST /api/ai/read` 로 한 번 판독하고, 오너가 고친 판독 글을 세션 `drawing` 으로 묶는다. 점수는 설명과 꼬리질문 답으로만 매긴다. **1판과 다른 점**: 그림 전용 "5절 present/weak/absent" 판정 대신 카드 루브릭 기준 판정을 그대로 쓴다 — 그림을 근거로 점수를 주는 경로를 만들지 않으려고. 판독 스키마에 길이 제한을 넣으면 llama.cpp 가 문법 변환에 실패해(400) 길이는 코드가 자른다 | ±600 |
| **B2** | `feat` 손코딩 + 숨은 테스트 | 1판 그대로 (계약 변경, `judge` 컨테이너). LLM 과 무관해 바뀌지 않는다. **구현 메모**: 자작 문제에 `slug` 를 달면(CONTRACT §3.6) 화면에 "코드로 답하기" 가 생긴다. 고정폭 입력란(자동완성 없음, Tab = 공백 4칸, Esc 뒤 Tab 은 포커스 이동) → `POST /api/ai/judge` 로 몇 번이고 돌려 첫 실패(입력·기대·실제)를 본다 → 설명과 함께 세션을 연다. 세션을 열 때 서버가 코드를 다시 돌려 결과를 저장한다. 코드는 답처럼 인용 근거가 되고, 테스트 결과는 문맥일 뿐 합계에 섞이지 않는다. `judge/` 는 Python 3.12 표준 라이브러리만 쓴다: 부모가 기대값을 들고 비교하고, 자식(rlimit CPU 5 s·주소 공간 256 MB·파일 1 MB·fd 32, 부모의 벽시계 10 s)은 입력만 받는다. **1판과 다른 점**: ① 내부 네트워크 대신 **네트워크 없음 + Unix 소켓**(공유 볼륨, 소켓 0600·uid 65532 = server 만 접속) — 닿을 주소 자체가 없다. ② 한 번에 하나만 돌리고 그동안 온 요청은 기다리지 않고 `429 JUDGE_BUSY` (판정기가 한 코어만 쓰게). ③ 숨은 테스트는 `content/judge/<cardId>/` 와 비공개 오버레이의 같은 자리 둘 다에서 읽는다. ④ 컨테이너에서는 자식에 **Landlock** 을 건다 (읽기·실행은 어디든, 쓰기는 자기 임시 디렉터리만, ABI 6+ 면 자기 영역 밖 신호·추상 소켓 금지). 같은 uid 라도 소켓을 지우거나 바꿔치지 못하고 judge 부모를 죽이지 못한다. Landlock 이 없는 커널이면 judge 가 뜨지 않는다 (fail closed). ABI 6 미만(Linux 6.12 전)이면 신호 범위 제한이 없어 후보 코드가 judge 를 죽일 수 있다 — 재시작이 되살리고 새는 것은 없다 (자기 앱의 잠깐 장애). judge 소켓에는 **judge 컨테이너 안 PID 네임스페이스의 peer 는 한 바이트도 읽기 전에 거절**한다 (`SO_PEERCRED` pid ≠ 0. server 는 다른 컨테이너라 0 으로 보인다): 반쯤 보낸 요청이 실행 뒤 남아 그 "tests" 가 샌드박스 밖 부모에서 실행되는 길을 막는다. Landlock 은 chmod 를 막지 않으므로 실행마다 소켓·디렉터리 권한을 0600/0700 으로 되돌린다. `/tmp` 는 64 MB·inode 8192 상한이고, 남은 파일을 못 지우면 judge 가 끝나 새 tmpfs 로 다시 뜬다. 실행마다 `kill(-1)` 로 남은 프로세스를 0 이 될 때까지 거두고, `PR_SET_DUMPABLE=0` 으로 `/proc/<부모>/mem` 읽기를 막고, 결과는 부모가 연(이름 없는) 파일의 fd 로만 받는다. 실행 뒤 소켓 inode 가 바뀌었으면 judge 가 스스로 끝나 재시작으로 다시 묶는다. ⑤ 숨은 테스트 결과는 턴 호출에만 넣고 채점 호출에는 넣지 않는다 (Codex 교차 리뷰: 결과가 감점 선택을 흔들어 같은 답의 합계가 바뀔 수 있다). 격리 테스트(무한 루프·네트워크·큰 파일·읽기 전용·메모리 폭탄·fork 폭탄·부모 메모리·judge 소켓 접속(전체·반쪽 요청)·소켓 바꿔치기·chmod·부모에 신호(ABI 6+)·깊은 잔여 디렉터리)는 `judge.yml` 이 compose 와 같은 옵션의 컨테이너로 돌린다 | ±900 |
| **C1** | `feat(server)` 발표 평가 | whisper-server 클라이언트(세그먼트 타임스탬프 사용, `-nt` 류 모드 금지를 테스트로 고정), 시간·침묵 계산, 발표 루브릭·청중 질문. **구현 메모**: 요청에 `no_timestamps=false` 를 늘 넣고(실측: 요청 값이 서버 기동 옵션을 이긴다), 시각 없는 세그먼트는 `502`. 녹음은 원본 그대로 보내고(`--convert`) 머리 바이트로 webm·mp4·ogg·wav 만 받는다. 평가 축은 structure·clarity·preparedness(카드일 때만), 점수마다 발표 인용 필수. 청중 질문은 코드가 고른다 (안 건드린 꼬리질문 → 인용된 약점 → 나머지). 실측(`say` 한국어 16초, 카드와 다른 주제): 전사 1.5 s, 평가 92 s(다른 평가와 GPU 경합), 준비도 1점과 인용이 정확했다. **1판과 다른 점**: 1판의 분당 비용 장부·OpenAI 대신 호스트 whisper-server. 발표 평가는 준비도(FSRS)와 잇지 않는다 (결정 11 게이트와 무관한 연습 도구). **Codex 리뷰 반영**: whisper `--convert` 는 ffmpeg 가 실패하면 녹음을 임시 디렉터리에 남긴다(실측) → 전용 `--tmp-dir` + 기동 때 비우기 + 60초 루프(2분 지난 파일 삭제), 해독 실패는 `503` 이 아니라 `400`; 인증·검사 뒤에 본문을 읽고 업로드는 한 번에 하나; 동시 평가는 모델을 한 번만; 인용은 발표 원문 구간으로; 자유 주제는 한 줄 + `<topic>` 울타리; 시각 비교는 ms 반올림, 말한 시간은 구간 합집합. 수용: `host.docker.internal` 해석 주소가 호스트인지는 검증하지 않는다 (A1 부터 Ollama 와 같은 경로, 사설·링크로컬 주소만 허용) | ±450 |
| **C2** | `feat(ui)` 발표 화면 | 1판 그대로. **구현 메모**: `/interview/present`(자유 주제) · `?cardId=`(AI 면접관 화면의 "이 카드로 발표 연습"). 녹음은 녹음기 하나를 `pause`·`resume` 한다 — 화면이 가려지면 일시정지해 그때까지를 보존하고 "이어서 / 여기까지" 를 고르게 한다 (녹음기 두 개의 webm·mp4 를 이어 붙이면 올바른 파일이 아니다). OS 가 마이크를 가져가 트랙이 끝나면 그때까지를 "녹음됨" 으로 둔다. 녹음 중 Wake Lock, 10분 30초 자동 정지, 32 kbps. 보안 컨텍스트가 아니거나 `stt` 가 꺼져 있으면 녹음 버튼을 끄고 글 발표(키보드 받아쓰기 안내)로. 녹음은 Server Action(FormData, `bodySizeLimit` 13 MB)이 Rust 로 넘기기만 한다. e2e 는 가짜 Ollama 가 가짜 whisper(`/<비밀>/inference`, `no_timestamps=false` 확인)도 하고, 마이크는 WebAudio 발진기 스트림으로 바꾼다 (`--use-fake-device-for-media-stream` 은 macOS 헤드리스에서 OS 마이크 권한을 기다리며 멈춘다). 실측(Pixel 7 뷰포트, `say` 발표를 `captureStream` 으로 녹음 → 실제 whisper + gemma4:12b): 전사 1.8 s, 평가 46 s, 두 세그먼트에 걸친 인용도 원문 그대로 | ±500 |

**테스트 (요청한 수용 기준 + 이번 개정)**

| 수용 기준 | 어떻게 | PR |
|---|---|---|
| 꼬리질문이 답에 따라 달라진다 (e2e, LLM 목) | 가짜 Ollama 서버(`tests/e2e/ollama-mock.ts`, `/api/chat` 응답 모양)를 `STUDY_LLM_URL` 로 연결. 나머지는 1판 §7.2 그대로 (답 X·Y·Z 가 각각 c3·c1·함정을 먼저 찌른다) | A2·A3 |
| 채점 근거가 카드 필드를 인용한다 | 1판 §7.2 그대로 | A2·A3 |
| ~~API 키가 클라이언트 번들에 없다~~ → **외부 유료 호출이 없다** | 키 자체가 없어졌으므로 §4.1 의 4종으로 바꾼다. 번들 검사는 "web 번들에 `11434`·`8178`·`host.docker.internal` 이 없음" 으로 남긴다 (브라우저가 모델 서버 주소를 알 이유가 없다) | A1 |
| Playwright 모바일 뷰포트에서 A·B·C 사용 가능 | 1판 §7.2 그대로 | A3·B1·B2·C2 |
| 손코딩 탈출 불가 (B2) | `judge/tests/test_isolation.py` 12종을 compose 와 같은 제한의 컨테이너에서 (CI `judge`). 다른 uid 는 소켓에 접속 못 함 | B2 |
| 로컬 모델 품질 | GRADER §4 평가 세트 132건을 `gemma4:12b`·`qwen3:8b` 로 실행. 합격선은 GRADER 와 같다 (verdict 일치 ≥ 90%, 주입 pass 0%). **미달이면 준비도 반영을 끈다** (§8 결정 11) | A2 |

CI 러너에는 GPU·모델이 없으므로 CI 는 전부 가짜 Ollama·가짜 whisper 로 돈다. 실제 모델 품질 측정은 로컬 스크립트(`make ai-eval`)로 하고 결과 파일을 PR 에 커밋한다.

---

## 8. 오너 결정 [개정]

| # | 결정 | 1판 확정 내용 | 영향 | 새 추천 |
|---|---|---|---|---|
| 1 | 과거 자가평가를 준비도에 셀지 | 세지 않는다 | **있음** (조건 추가) | 세지 않는다 **+ 결정 11 의 품질 관문을 통과한 뒤에만 AI 점수를 준비도에 반영** |
| 2 | 호출 경로 | AI Gateway 폐기, Anthropic·OpenAI 직접 | **바뀜** | **Gateway·유료 제공자 모두 폐기.** server → 호스트 Ollama·whisper-server (루프백) |
| 3 | 화이트보드 캔버스 | 사진 + 최소 펜 캔버스 | 없음 | 그대로 |
| 4 | 발표 주제 | 카드 + 자유 주제(정확성 평가 끔) | 없음 | 그대로 |
| 5 | 원본 이미지·오디오 보관 | 보관 안 함 | 없음 | 그대로 |
| 6 | 비용 상한 | (변경 요청) "비용 $0" | **바뀜** | **예산 장부 삭제, §4.1 외부 호출 0 보장 + §2.3 자원 상한** |
| 7 | AI 라우트에 `STUDY_API_TOKEN` 필수 | 필수 | 근거만 바뀜 | 필수 유지 (과금 → GPU 점유·기록 조작 방지). 비용이 한 줄이다 |
| 8 | 손코딩 언어 | Python 만 | 없음 | 그대로 |
| 9 | 모델 | Sonnet 5.5 단일 | **바뀜** | **`gemma4:12b` 단일 (텍스트·이미지)**, 턴 thinking 끔·채점 켬. A2 평가 세트에서 `qwen3:8b` 와 비교해 확정 |
| 10 | 외부 AI 전송 고지 | 첫 실행 1회 동의 | **바뀜** | **동의 불필요** (아무것도 나가지 않는다). 대신 "로컬 모델 채점의 한계" 안내 1회 |
| **11 (신규)** | 로컬 채점을 준비도에 반영하는 조건 | – | – | **GRADER 평가 세트 합격선(verdict 일치 ≥ 90%, 총점 MAE ≤ 1.0, 주입 pass 0%)을 넘은 모델만 반영.** 미달이면 AI 점수는 "참고" 로만 보이고 준비도는 계산하지 않는다 |
| **12 (신규)** | 호스트에 상시 띄울 서비스 | – | – | **Ollama(이미 설치) + whisper-server 를 launchd 로 상시 실행**, 모델 약 9 GB 보관. 연습할 때 Mac 이 깨어 있어야 한다 (폰에서 쓸 때도) |

## 9. 품질 손실 — 유료 모델 대비 무엇이 약해지나 [개정]

솔직한 평가다. 실측 표본이 작다는 점(카드 1장·답 2개·그림 1장·TTS 음성)을 먼저 밝힌다.

| 영역 | 약해지는 것 | 근거 | 대응 |
|---|---|---|---|
| 빈 곳 판정 | 미묘한 누락을 "covered/partial" 로 너그럽게 보는 경향. 같은 계열에서 큰 모델이 더 틀리기도 했다 (`qwen3:14b` 의 Y 판정) | §1.2 | 선택은 코드가 한다. 평가 세트(결정 11)로 확인하기 전에는 준비도에 넣지 않는다 |
| 꼬리질문 깊이 | 틀린 방향은 아니지만 "구체적으로 설명해 주시겠어요?" 형 질문이 잦다. 카드에 없는 심화(예: 핫 키, 일관성 모델 선택의 실패 사례)로 파고드는 능력이 떨어질 것으로 본다 [판단] | §1.2 질문 예 | 후보가 약하면 카드 고정 `followUps` 를 쓴다 (선택 규칙 3번). 카드의 꼬리질문 품질이 바닥을 받친다 |
| 채점 | 4축 점수의 변별력(2 vs 3)이 낮을 것 [판단]. 주입에 더 약할 수 있다 | 미측정 | 합산은 코드, 인용 검증, 평가 세트 주입 유형 |
| 속도 | 턴 8~19초, 채점·판독 1~2분 (유료 API 는 수 초) | §1.2·§1.3 | 진행 표시. 턴은 thinking 끔 |
| 그림 판독 | 인쇄체 사진은 잘 읽지만 **한글 손글씨는 미측정**이고 더 나쁠 것이다. 빠른 모드에서는 없는 화살표를 지어냈다 | §1.3 | 판독은 질문 근거로만, 오너가 판독을 고칠 수 있다 |
| 전사 | 실제 발표의 추임새·영어 용어·잡음에서 CER 상승. 숫자 표기가 바뀐다("백 배"→"100배") | §1.4 | 인용 검증은 전사 텍스트 기준이라 영향이 없다. 표기 차이는 정규화 규칙에 숫자 변환을 넣지 않는다(전사 그대로 인용) |
| 가용성 | Mac 이 꺼지거나 잠들면 AI 기능이 없다. 다른 무거운 작업(Newton 의 MLX 학습 등)과 GPU·메모리를 나눈다 | – | `AI_UNAVAILABLE` → 자가평가 모드 |

**장점도 있다**: 비용 걱정 없이 평가 세트를 반복해서 돌릴 수 있고, 답이 기기 밖으로 나가지 않으며, `temperature 0`·`seed` 로 재현성이 더 좋다.

## 10. 공용 파일 변경 [개정]

1판 §9 와 같고 다음만 바뀐다: `docker-compose.yml`·`.env.example` 에 **API 키 env 를 넣지 않는다**. 대신 server 에 `STUDY_LLM_URL`·`STUDY_LLM_MODEL`·`STUDY_STT_URL` 과 `extra_hosts` 를 넣는다. server `mem_limit` 은 미디어를 잠시 들고 있으므로 128m → 256m. `docs/GRADER.md` D4(Haiku→Sonnet 캐스케이드)·D7(Gateway)과 `docs/AGENTS.md` 6번 행(런타임 grader 모델)·`docs/ARCHITECTURE.md` LLM 행은 A1 에서 "로컬 Ollama" 로 고친다. `components/ui/*`·`components/common/*` 는 바꾸지 않는다.

## 11. 출처

- 실측: 이 Mac, 2027-01-01. 스크립트와 입력은 부록.
- Ollama Gemma 4 태그·크기·비전 지원: <https://ollama.com/library/gemma4>, Qwen3-VL: <https://registry.ollama.ai/library/qwen3-vl>
- whisper.cpp: <https://github.com/ggml-org/whisper.cpp>, 모델 <https://huggingface.co/ggerganov/whisper.cpp>, VAD <https://huggingface.co/ggml-org/whisper-vad>. mlx-whisper 대 whisper.cpp 비교(영어 1회): <https://notes.billmill.org/dev_blog/2026/01/updated_my_mlx_whisper_vs._whisper.cpp_benchmark.html>
- 구독 CLI 약관: §1.5 표의 링크
- 이 레포: `docs/GRADER.md`, `docs/API.md` §4.5·§6, `docs/SELF_HOSTING.md`, `docs/ARCHITECTURE.md`, `docs/INTERVIEW_RESEARCH.md` §3.3·§4

## 부록: 재현

스크립트는 저장소 밖 `/tmp/aibench/` 에서 돌렸다 (레포에 넣지 않는다: 측정 코드이고 A2 에서 `make ai-eval` 로 정식화한다).

- 텍스트: `text_bench.py MODEL [think]` — 카드 `io-sd-c01`(#101 브랜치) + 답 X·Y, Ollama `/api/chat`, `format`=JSON 스키마, `temperature 0`, `num_ctx 8192`. 인용 검증은 공백·문장부호 제거 후 부분문자열.
- 이미지: Chrome headless 로 SVG → PNG(1400×900), ffmpeg `rotate=4°, gblur σ1.6, noise 18, eq contrast 0.85, scale 1100` → JPEG. `vision_bench.py MODEL IMAGE` 가 상자 8개·화살표 7개·수치 메모를 기대값과 비교한다.
- 음성: `say -v Yuna -f talk.txt` → 16 kHz mono WAV(43.2 s), 14회 이어 붙여 605 s. `whisper-cli -m ggml-large-v3-turbo-q5_0.bin -l ko` (타임스탬프 출력), CER = 영숫자만 남긴 문자 편집거리 ÷ 원문 길이.
