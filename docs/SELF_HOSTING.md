# SELF_HOSTING (Docker)

내 컴퓨터에서 study_platform 을 컨테이너로 띄우는 절차. 쿠버네티스는 `SELF_HOSTING_KUBERNETES.md`.

**전제**: `main` 체크아웃 (앱 `app/`, `pipeline/`, Rust 서버 `server/` 가 모두 있다. PR #1~#7).

## 구성

| 서비스 | 이미지 | 역할 | 상시 실행 |
|---|---|---|---|
| `web` | `ghcr.io/elephantoid/study_platform-web` | Next.js 앱 (standalone, UID 1000, 읽기 전용 루트) | ○ |
| `server` | `ghcr.io/elephantoid/study_platform-server` | Rust 콘텐츠 API + 복습(FSRS) API (`docs/API.md`, distroless, UID 65532, 읽기 전용 루트, 쓰는 곳은 `/data` 볼륨 하나) | ○ |
| `judge` | `ghcr.io/elephantoid/study_platform-judge` | 손코딩 숨은 테스트 실행기 (`judge/`, Python 표준 라이브러리만). **네트워크 없음**, 읽기 전용 루트(`/tmp` 만 64 MB tmpfs), 권한 전부 버림, pids 64·메모리 256m·CPU 0.5, 후보 코드에 Landlock. server 와는 볼륨 `judge-sock` 의 Unix 소켓으로만 잇는다 (UID 65532 끼리, 소켓 0600) | ○ |
| `pipeline` | `ghcr.io/elephantoid/study_platform-pipeline` | 수집 CLI `ingest` | ✕ (필요할 때 한 번씩) |
| (호스트) Ollama | brew `ollama` | 로컬 LLM (`gemma4:12b`). AI 면접관 채점·꼬리질문 | ○ launchd (아래 **로컬 AI**) |
| (호스트) whisper-server | brew `whisper-cpp` | 로컬 음성 전사 (발표 연습) | ○ launchd (아래 **로컬 AI**) |

저장되는 앱 데이터는 **복습 기록 하나**다: server 가 SQLite 파일 `/data/study.db` 에 카드별 FSRS 상태와 평가 로그를 쓴다 (API.md §4). 카드 본문은 DB 에 복제하지 않는다. compose 는 `/data` 에 이름 있는 볼륨 `study-data` 를 붙인다 (아래 **백업**).

> **경고: 인증이 없다.** 혼자 쓰는 앱이라 로그인·계정이 없다 (주인 결정 2026-12-01). web 이나 server 포트에 닿는 사람은 누구나 복습 기록을 보고 평가를 제출할 수 있다. 그래서 두 포트 모두 기본으로 `127.0.0.1` 에만 열린다. 다른 기기에서 쓰려면 포트를 `0.0.0.0` 으로 열지 말고 인증이 있는 리버스 프록시(Tailscale, Cloudflare Access, oauth2-proxy 등) 뒤에 web 만 둔다. 추가 방어로 `.env` 에 `STUDY_API_TOKEN`(16자 이상, `openssl rand -hex 24`)을 넣으면 server 의 쓰기 API 가 Bearer 토큰을 요구한다. web 은 같은 값을 서버 쪽에서만 붙이므로 브라우저에 노출되지 않는다. 단 토큰은 server 직접 접근만 막는다: web 을 연 사람은 web 을 통해 여전히 평가할 수 있다 (API.md §4.5).

**server 는 한 개만 띄운다.** SQLite 파일 하나를 연결 하나로 쓰는 전제라 `docker compose up --scale server=2` 같은 구성은 쓰지 않는다.

**web 은 카드·토픽·카드 상세(꼬리질문 포함)를 server API 에서 읽는다.** compose 는 web 에 `STUDY_API_URL=http://server:8080` 을 넣고, server 가 `healthy`(기동 때 콘텐츠 검증 통과)가 된 뒤에 web 을 띄운다(`depends_on: condition: service_healthy`). 데이터 소스는 `lib/content/source.ts` 한 곳에서 고른다.

| `STUDY_API_URL` (web 런타임 env) | 카드·토픽·카드 상세 | 대시보드·출처 목록 |
|---|---|---|
| 있음 (compose·k8s 기본) | **요청 때** Rust API (`/api/cards`, `/api/cards/{id}`, `/api/topics`) | 빌드 때 `content/` (API 에 엔드포인트가 없다, API.md §6) |
| 없음·빈 값 | 요청 때 이미지에 구운 `content/` (`lib/content/load.ts`) | 같음 |

- 카드 페이지(`/questions`, `/questions/{id}`, `/review`)는 요청 때 렌더링한다. 그래서 **빌드에 server 가 필요 없고**, 같은 이미지를 두 방식으로 쓴다. 대시보드는 지금처럼 빌드 때 정적으로 만든다.
- **server 가 죽으면** 카드 페이지는 500 을 낸다(로그에 `ContentApiError: content API unreachable`). 파일로 몰래 되돌아가지 않는다: API 를 쓰기로 했는데 다른 데이터가 보이면 설정 오류가 가려진다. 대시보드는 정적이라 계속 뜬다. web healthcheck(`/`)도 그래서 API 와 무관하다.
- 파일 모드로 띄우려면 `.env` 에 `WEB_STUDY_API_URL=` (빈 값). compose 변수 이름을 따로 둔 이유: 호스트 셸의 `STUDY_API_URL`(로컬 parity 용 `127.0.0.1`)이 컨테이너로 새지 않게.
- 두 소스가 같은 값을 내는지는 CI `web / parity` 잡이 본다 (HTTP 응답 ↔ 파일 로더, `source.ts` API 모드 ↔ 파일 모드, API 모드 Playwright).

| | web | server |
|---|---|---|
| 콘텐츠를 읽는 때 | 카드: **요청** 때 server 에서. 대시보드: **빌드** 때 (이미지에 구워짐) | **기동** 때. compose 는 레포의 `content/`·`videos.json` 을 읽기 전용(`:ro`)으로 마운트 |
| 콘텐츠를 고친 뒤 | 카드만이면 `docker compose restart server` 로 web 에도 보인다. 토픽 구조를 바꿨으면 `docker compose up -d --build web` 도 | `docker compose restart server` (기동 때 검증하고, 틀리면 뜨지 않는다) |

**복습(`/review`)은 API 모드에서 바로 저장된다.** 로그인 없이 오늘의 큐(복습할 카드 + 하루 한도만큼의 새 카드)를 보여 주고, 평가하면 서버가 FSRS 로 다음 복습 시각을 정해 저장한다. 새로고침·재시작해도 진도가 남는다. 파일 모드(`WEB_STUDY_API_URL=`)에서는 저장소가 없어 `/review` 가 "저장되지 않는 데모"라고 표시한다. 문항 화면의 답안 제출·꼬리질문은 아직 데모 로그인(`NEXT_PUBLIC_DEMO_AUTH=1` 빌드)으로만 열리고 저장되지 않는다.

| 설정 (`.env`) | 기본 | 내용 |
|---|---|---|
| `STUDY_NEW_CARDS_PER_DAY` | `20` | 하루에 처음 보여 줄 새 카드 수 |
| `STUDY_UTC_OFFSET` | `+09:00` | "오늘"의 자정 기준 |
| `STUDY_API_TOKEN` | (없음) | 위 경고 참고. 바꾼 뒤 `docker compose up -d` |
| `STUDY_DATA` | `study-data` (볼륨) | `./data` 처럼 경로를 주면 호스트 디렉터리에 둔다 (Linux 는 UID 65532 가 쓸 수 있어야 한다: `sudo chown 65532:65532 data`) |

## 기동 (5분)

Docker Desktop 또는 Rancher Desktop(moby) 이 켜져 있으면 된다.

```sh
cp .env.example .env            # 선택. 기본값으로도 뜬다
docker compose up -d --build --wait
open http://localhost:8090      # 포트는 .env 의 WEB_PORT (server 는 SERVER_PORT, 기본 8091)
```

같은 일을 하는 make 타깃: `make docker-up` (web·server 를 함께 띄운다). server 만: `docker compose up -d --build --wait server`.

- `--wait` 는 healthcheck 가 통과할 때까지 기다리고, 실패하면 0 이 아닌 코드로 끝난다.
- 기본은 `127.0.0.1` 에만 열린다. 로그인이 없으니 `WEB_BIND`·`SERVER_BIND=0.0.0.0` 은 믿는 네트워크에서만 쓴다.
- 기본 포트가 8090 인 이유: 8080 은 다른 셀프호스팅 앱(openGym 등)과 자주 겹친다.

compose 없이 이미지만 띄우려면:

```sh
docker build -t ghcr.io/elephantoid/study_platform-web:local .
docker run -d --name study-web -p 127.0.0.1:8090:3000 --read-only \
  --tmpfs /tmp --tmpfs /app/.next/cache:uid=1000,gid=1000 \
  ghcr.io/elephantoid/study_platform-web:local

make server-image     # = docker build -f server/Dockerfile -t ghcr.io/elephantoid/study_platform-server:local .
docker run -d --name study-server -p 127.0.0.1:8091:8080 --read-only --cap-drop ALL \
  ghcr.io/elephantoid/study_platform-server:local     # 이미지에 구운 content/ 를 쓴다
```

### 다른 기기(폰)에서: Tailscale serve

web 만 tailnet 안에 HTTPS 로 연다. 포트는 `127.0.0.1` 바인딩 그대로 두고, server(8091)는 열지 않는다. Funnel(공개 인터넷)은 쓰지 않는다.

```sh
tailscale serve --bg --https=443 http://127.0.0.1:8090   # https://<기기>.<tailnet>.ts.net/
tailscale serve status                                   # (tailnet only) 확인
tailscale funnel status                                  # funnel 항목이 없어야 한다
```

- **443 이 비어 있어야 한다.** Rancher Desktop 은 k3s 의 `LoadBalancer` 서비스 포트를 호스트의 모든 인터페이스(`*:80`·`*:443`)로 포워드하고, 이 포워드가 `--https=443` 을 가린다. 그러면 Let's Encrypt 인증서 대신 `TRAEFIK DEFAULT CERT` 나 `Kubernetes Ingress Controller Fake Certificate` 가 나온다. 확인: `kubectl get svc -A | grep LoadBalancer` 에 80/443 이 없어야 한다. 흔한 점유자와 조치:
  - k3s 내장 traefik: `rdctl set --kubernetes.options.traefik=false` (되돌리기 `=true`)
  - ingress-nginx 컨트롤러: Service 를 ClusterIP 로 (`kubectl -n ingress-nginx patch svc ingress-nginx-controller -p '{"spec":{"type":"ClusterIP"}}'`). 바꾸기 전에 `kubectl get svc -o yaml` 로 저장해 두고, 되돌릴 때는 그것을 `kubectl apply` 한다.
  - 443 을 비울 수 없으면 다른 포트(예: `--https=8444`)를 쓴다. 주소는 `https://<기기>.<tailnet>.ts.net:8444`.
- `--bg` 설정은 tailscale 설정에 남아 재부팅 뒤에도 유지된다. 단 Tailscale 앱과 Docker 런타임이 로그인 때 떠야 실제로 열린다.
- 끄기: `tailscale serve --https=443 off`.

## 확인

```sh
docker compose ps                            # web, server 둘 다 (healthy)  — make docker-health
curl -fsS -o /dev/null -w '%{http_code}\n' http://localhost:8090/   # 200
curl -fsS http://localhost:8091/api/health   # {"status":"ok","version":"0.1.0","cards":386}
docker compose logs -f web server
```

| 이미지 | HEALTHCHECK |
|---|---|
| web | `wget` 으로 `/` (alpine 이라 셸이 있다). web 에는 `/api/health` 가 없다 |
| server | `CMD ["/app/study-server", "--healthcheck"]` (exec 형식). distroless 라 셸·curl 이 없어서 바이너리가 자기 `GET /api/health` 를 불러 2xx 면 0, 아니면 1 로 끝난다 (`server/src/healthcheck.rs`). 손으로: `docker compose exec server /app/study-server --healthcheck; echo $?` |

## 로컬 AI (선택, 비용 $0)

AI 면접관·화이트보드·발표 연습은 **이 Mac 에서 도는 모델만** 쓴다 (`docs/AI_INTERVIEWER.md`). 유료 API 키는 없다. 모델 서버 두 개는 GPU(Metal)를 써야 해서 컨테이너가 아니라 **호스트의 launchd 사용자 에이전트**로 띄우고, **127.0.0.1 에만** 바인딩한다. 컨테이너 server 는 `host.docker.internal` 로 닿는다. 꺼져 있으면 AI 화면은 자가평가로 진행한다 (`503 AI_UNAVAILABLE`).

AI 라우트는 `STUDY_API_TOKEN` 이 있어야 생긴다. `.env` 에 토큰부터 넣는다. 화면은 `/interview/ai/<카드 id>` (모의면접 문항의 "AI 면접관으로 연습") 이다.

**1. Ollama** (모델 약 8 GB)

```sh
brew install ollama
printf '{\n  "disable_ollama_cloud": true\n}\n' > ~/.ollama/server.json   # 클라우드 모델·웹 검색 끔 (로컬 전용)
brew services start ollama            # ~/Library/LaunchAgents/sh.brew.ollama.plist (옛 brew 는 homebrew.mxcl.ollama), 127.0.0.1:11434
ollama pull gemma4:12b
grep "cloud disabled" /opt/homebrew/var/log/ollama.log | tail -1   # Ollama cloud disabled: true
```

`OLLAMA_HOST=0.0.0.0` 이나 `OLLAMA_ORIGINS` 는 설정하지 않는다 (LAN 노출, 브라우저의 직접 호출 허용). 끄기: `brew services stop ollama`. 클라우드 차단은 server 도 따로 한다 (모델 목록의 `remote_host`, API.md §8.1): 둘 중 하나가 빠져도 나머지가 막는다.

**2. whisper-server** (모델 약 0.6 GB). whisper-server 는 모든 Origin 에 CORS 를 열어 주므로 아무 웹 페이지나 전사를 시킬 수 있다. 그래서 **비밀 경로**(`--request-path`)를 건다.

```sh
brew install whisper-cpp ffmpeg
mkdir -p ~/.local/share/study-platform/models ~/.config/study-platform ~/Library/Logs/study-platform \
  ~/Library/Caches/study-platform/whisper
curl -fL -o ~/.local/share/study-platform/models/ggml-large-v3-turbo-q5_0.bin \
  https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin
(umask 077; openssl rand -hex 16 > ~/.config/study-platform/stt-path-secret)
(umask 077; touch .env); chmod 600 .env
echo "STUDY_STT_PATH_SECRET=$(cat ~/.config/study-platform/stt-path-secret)" >> .env
```

`~/Library/LaunchAgents/local.study-platform.whisper-server.plist` (권한 600). 비밀값은 plist 에 적지 않고 기동 때 파일에서 읽는다. **녹음이 디스크에 남지 않게** 한다 (결정 5): `--convert` 는 올라온 녹음과 변환한 WAV 를 `--tmp-dir` 에 쓰고, 성공하면 지우지만 **ffmpeg 가 실패하면(잘린 녹음 등) 지우지 않는다** (실측: `500 FFmpeg conversion failed.` 뒤 파일이 남았다). 그래서 전용 디렉터리(`…/whisper/tmp`, 700)를 쓰고, 기동 때 비우고, 같은 작업 안의 루프가 60초마다 2분 지난 파일을 지운다 — 남더라도 약 3분 안에 사라진다. 그 디렉터리에는 whisper 의 임시 파일만 둔다. whisper-server 는 비밀 경로를 인자로만 받으므로 **같은 Mac 의 다른 로컬 사용자는 `ps` 로 볼 수 있다**: 이 비밀은 브라우저(다른 Origin)를 막는 용도이고, 로컬 사용자를 막지는 않는다.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>local.study-platform.whisper-server</string>
  <key>ProgramArguments</key>
  <array>
    <string>/bin/sh</string><string>-c</string>
    <string>T="$HOME/Library/Caches/study-platform/whisper/tmp"; mkdir -p -m 700 "$T"; find "$T" -type f -delete; (while sleep 60; do find "$T" -type f -mmin +2 -delete; done) &amp; exec /opt/homebrew/bin/whisper-server --host 127.0.0.1 --port 8178 -l ko --convert --tmp-dir "$T" -m "$HOME/.local/share/study-platform/models/ggml-large-v3-turbo-q5_0.bin" --request-path "/$(cat "$HOME/.config/study-platform/stt-path-secret")"</string>
  </array>
  <key>EnvironmentVariables</key><dict><key>PATH</key><string>/opt/homebrew/bin:/usr/bin:/bin</string></dict>
  <key>WorkingDirectory</key><string>/Users/YOU/Library/Caches/study-platform/whisper</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ThrottleInterval</key><integer>30</integer>
  <key>ProcessType</key><string>Background</string>
  <key>StandardOutPath</key><string>/Users/YOU/Library/Logs/study-platform/whisper-server.log</string>
  <key>StandardErrorPath</key><string>/Users/YOU/Library/Logs/study-platform/whisper-server.log</string>
</dict>
</plist>
```

```sh
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/local.study-platform.whisper-server.plist   # 켜기 (로그인 때 자동)
launchctl bootout   gui/$(id -u)/local.study-platform.whisper-server                              # 끄기 (다음 로그인까지)
# 영구히 끄려면 bootout 뒤 plist 를 다른 곳으로 옮긴다
```

**3. 확인**

```sh
lsof -nP -iTCP:11434 -iTCP:8178 -sTCP:LISTEN        # 둘 다 127.0.0.1 만
curl -s -o /dev/null -w '%{http_code}\n' -F file=@a.wav http://127.0.0.1:8178/inference   # 404 (비밀 경로 없이)
docker compose up -d server && docker compose logs server | grep -i "AI"                 # "local AI model ready"
# 토큰을 명령행 인자에 두지 않는다 (ps 에 보인다): 헤더를 표준 입력으로 준다
printf 'Authorization: Bearer %s\n' "$STUDY_API_TOKEN" | curl -s -H @- http://localhost:8091/api/ai/status   # {"available":true,…}
```

- `host.docker.internal` 은 Docker Desktop·Rancher Desktop 이 호스트 루프백으로 이어 준다 (Rancher Desktop 실측: `192.168.5.2` → 호스트 `127.0.0.1:11434`). compose 에 `extra_hosts: host.docker.internal:host-gateway` 를 **넣지 않는다**: 그러면 VM 의 브리지(`172.17.0.1`)로 바뀌어 루프백에 바인딩한 Ollama 에 닿지 않는다 (실측 `Connection refused`).
- Linux 의 Docker Engine 에는 이 이름이 호스트 루프백으로 가지 않는다. 그때는 server 를 호스트에서 직접 띄운다: `make -f mk/rust.mk server-run` (기본 `STUDY_LLM_URL=http://127.0.0.1:11434`).
- Mac 이 잠자면 AI 가 없다. 폰에서 쓸 때도 Mac 이 깨어 있어야 한다.

**4. 손코딩 (judge)** — compose 가 `judge` 를 먼저 띄우고(소켓 볼륨 권한 때문. healthy 는 기다리지 않는다), server 는 `STUDY_JUDGE_SOCKET=/run/judge/judge.sock` 으로 접속한다. 모델과 무관하다: 후보자 코드를 실제로 돌리는 유일한 곳이라 가장 좁게 가둔다. 끄려면 `.env` 에 `STUDY_JUDGE_SOCKET=` (빈 값) — 화면에서 "코드로 답하기" 가 사라진다. 확인: `/api/ai/status` 의 `"judge":true`. 후보자 코드가 judge 를 죽이면 `restart: unless-stopped` 가 다시 띄우고, 그동안 실행은 `503 JUDGE_UNAVAILABLE` 이다. compose 밖(`server-run`)에서는 `python3 -I judge/judge.py --socket /tmp/judge.sock` 를 띄우고 `STUDY_JUDGE_SOCKET=/tmp/judge.sock` — 이때는 컨테이너 격리가 없으니 남의 코드를 돌리지 않는다. 컨테이너의 judge 는 **Landlock**(Linux 5.13+, Docker Desktop·Rancher Desktop VM 은 켜져 있다. 실측 Rancher Desktop ABI 7)이 없으면 `judge: Landlock is not available` 을 찍고 뜨지 않는다. 그래도 web·server 는 뜨고 손코딩 실행만 `503` 이다. 화면에서 아예 숨기려면 `.env` 에 `STUDY_JUDGE_SOCKET=`.

## 수집 파이프라인

```sh
docker compose build pipeline      # pipeline/ 코드나 overrides/ 를 고쳤을 때마다
docker compose run --rm pipeline check
docker compose run --rm pipeline transcripts --only cs329z-2026au-l01
```

| 단계 | 컨테이너 | 이유 |
|---|---|---|
| `check` `extract` `videos` `transcripts` | ○ | 단, `transcripts` 의 Defuddle 대체 경로는 `npx` 가 없어 쓰지 못한다 (yt-dlp 경로만) |
| `audit` `repos` `all` | ✕ | GitHub CLI `gh` 와 로그인이 필요하다 |
| `gate` | ✕ | `git` 저장소와 터미널 확인이 필요하다 |

✕ 는 호스트에서 `cd pipeline && uv run ingest <단계>` 로 돌린다. 검증용 hook 과 CI 도 지금처럼 호스트에서 돈다.

마운트: `content/` 와 `pipeline/manifests/` 는 레포의 것을 그대로 읽고 쓴다. 자막 원본은 `~/.cache/study-platform/raw` (호스트 CLI 와 공유, `STUDY_RAW_HOST_DIR` 로 변경) 이며 **레포 안으로 옮기지 않는다**.

Linux 에서는 처음 실행하기 전에 `mkdir -p ~/.cache/study-platform/raw` 를 하고 `.env` 의 `HOST_UID`·`HOST_GID` 를 `id -u`·`id -g` 로 맞춘다. 안 그러면 파일 소유자가 어긋난다.

## 이미지 태그 규칙

`ghcr.io/elephantoid/study_platform-<service>:<tag>`

| 태그 | 쓰임 |
|---|---|
| `local` | 내 컴퓨터에서 빌드한 것. 기본값 |
| `<git 짧은 SHA>` | 특정 커밋을 고정해 되돌릴 때. `IMAGE_TAG=$(git rev-parse --short HEAD) make docker-build` |
| `vX.Y.Z` | 릴리스 (아직 없음) |

`latest` 는 쓰지 않는다. **레지스트리에 올린 이미지는 아직 없으므로 `docker compose pull` 은 실패한다.** 올리기로 하면 이 이름 그대로 push 하면 되고 compose 파일은 안 고쳐도 된다.

베이스 이미지는 `Dockerfile`, `pipeline/Dockerfile` 에 태그 + digest 로 고정돼 있다. 올릴 때 새 digest 는 `docker buildx imagetools inspect <image>:<tag>` 로 얻는다.

## 백업

| 데이터 | 위치 | 백업 |
|---|---|---|
| 문항·노트, manifest | `content/`, `pipeline/manifests/` | git |
| 자막·레포 원본 | `~/.cache/study-platform/raw` | 다시 받을 수 있는 캐시지만, 영상이 비공개가 되면 못 받는다. 개인 보관만 하고 공개 장소에 올리지 않는다: `tar czf ~/study-raw-$(date +%F).tgz -C ~/.cache/study-platform raw` |
| 복습 기록 (FSRS 상태·평가 로그) | 볼륨 `study-data` 의 `study.db` (+ `-wal`, `-shm`) | 아래 명령. 실행 중인 파일을 그냥 복사하면 WAL 이 빠져 깨질 수 있으니 server 를 멈추고 디렉터리째 복사한다 |
| 답안·채점 결과 | 아직 없음 | |

```sh
# 백업 (보통 1초 안에 끝난다)
docker compose stop server && docker compose cp server:/data ./study-backup-$(date +%F) && docker compose start server
# 되돌리기: 백업 디렉터리의 파일을 볼륨에 다시 넣는다
docker compose stop server && docker compose cp ./study-backup-YYYY-MM-DD/. server:/data && docker compose start server
```

**`docker compose down -v` 는 복습 기록 볼륨까지 지운다.** 평소에는 `down`(볼륨 유지)만 쓴다. 개인 학습 기록이므로 공개 장소·레포에 올리지 않는다 (`.gitignore` 가 `data/`·`*.db` 를 막는다).

## 업데이트와 정리

```sh
git pull && docker compose up -d --build --wait   # 업데이트 (한 줄로: make redeploy, 아래)
docker compose stop                               # 멈추기만
docker compose down                               # 컨테이너·네트워크 삭제. 복습 기록 볼륨·이미지는 남는다 (-v 를 붙이면 볼륨도 지운다)
```

되돌리기: 이전 SHA 태그 이미지가 있으면 `IMAGE_TAG=<sha> docker compose up -d --no-build`.

`make redeploy` 는 main 체크아웃(커밋 안 된 변경 없음)에서 `git fetch` + `merge --ff-only origin/main` → `make redeploy-backup`(server 를 잠깐 멈추고 `/data` 를 `~/backups/study_platform/study-data-<시각>/` 로 복사, `BACKUP_DIR` 로 변경) → 지금 `:local` 이미지를 `:prev` 로 태그 → `up -d --build --wait` → `/api/health`·web `/`·복습 기록 수(`tracked`·`totalReviews`) 출력 순서로 돈다. 볼륨은 지우지 않는다. 직전 이미지로 되돌리기: `IMAGE_TAG=prev docker compose up -d --no-build` (DB 마이그레이션이 있었다면 아래 `schema version` 항목처럼 백업에서 되돌린다).

## 문제 해결

| 증상 | 원인과 조치 |
|---|---|
| `package.json 이 없다` / `"/package-lock.json": not found` | 앱이 없는 브랜치다. 위 **전제** 참고 |
| `port is already allocated` | `.env` 의 `WEB_PORT`·`SERVER_PORT` 를 바꾼다 |
| `unhealthy` | `docker compose logs web`. 앱이 루트(`/`)에서 2xx 를 주는지 본다 |
| 브라우저에 `Bad Request: host not allowed` | web 은 `localhost`·`127.0.0.0/8`·`[::1]`·`*.localhost` 만 받는다 (DNS rebinding 방어, `proxy.ts`). 다른 이름(Tailscale·LAN 이름)으로 열면 `.env` 의 `STUDY_ALLOWED_HOSTS` 에 쉼표로 넣는다. IP 로 열지 말고 이름을 쓴다 |
| server 가 `Restarting` / 바로 종료 | `docker compose logs server`. 콘텐츠 검증 실패면 원인 목록이 찍힌다 (`make check`·`make server-test` 로 재현) |
| server `Permission denied` (마운트) | 컨테이너 사용자 65532 가 `content/` 를 읽을 수 있어야 한다. 파일이 `600` 이면 `644` 로 |
| server 가 `cannot open the review database` 로 종료 | `/data` 에 쓸 수 없다. 기본 볼륨이면 생기지 않는다. `STUDY_DATA=./data` 로 바꿨다면 그 디렉터리 소유자를 65532 로 (`sudo chown 65532:65532 data`, macOS Docker Desktop 은 불필요) |
| server 가 `schema version N is newer` 로 종료 | 더 새 버전 server 가 DB 를 마이그레이션한 뒤 옛 이미지로 되돌렸다. 새 이미지로 다시 올리거나 백업에서 되돌린다 (마이그레이션은 앞으로만 간다) |
| `/review` 평가가 "API 토큰이 맞지 않아" | web 과 server 의 `STUDY_API_TOKEN` 이 다르다. 둘 다 `.env` 의 같은 변수를 읽으므로 `docker compose up -d` 로 다시 만든다 |
| 카드 페이지(`/questions`)만 500 | web 이 server 에 닿지 않는다. `docker compose ps server`, `docker compose logs web` 의 `ContentApiError` 주소 확인. `docker compose exec web wget -qO- http://server:8080/api/health` |
| 빌드가 `mv next.config.ts` 에서 실패 | 앱 설정 파일 이름이나 형식(함수형 설정 등)이 바뀌었다. `Dockerfile` 의 standalone 래퍼를 맞춘다 |
| pipeline `Permission denied` | `HOST_UID`·`HOST_GID` (위 Linux 안내) |
| server 가 `STUDY_LLM_URL=… is not valid` 로 종료 | AI 주소는 `http://` + `127.0.0.1`·`localhost`·`[::1]`·`host.docker.internal` 만 받는다 (외부 호출 0 보장, API.md §8.1) |
| `/api/ai/status` 가 `available: false` | `docker compose logs server` 의 `ai:` 줄. `cannot connect` 면 `brew services list`, `not pulled` 면 `ollama pull gemma4:12b`, `runs remotely` 면 클라우드 모델이다 (쓰지 않는다) |
| 녹음 발표가 `400 … could not be decoded` | whisper `FFmpeg conversion failed`: 녹음이 잘렸거나(중단된 iOS 녹음) 오디오가 아니다. 모든 녹음이 그렇다면 `brew list ffmpeg`, 그리고 plist 의 `--tmp-dir` 디렉터리에 쓸 수 있는지 (위 **로컬 AI** 2) |

## 앞으로 생길 것의 자리

코드가 생기는 PR 에서 아래에 맞춰 붙인다.

| 생길 것 (ARCHITECTURE) | compose | k8s |
|---|---|---|
| ~~Postgres~~ | 단일 사용자라 server 안의 SQLite 로 대신했다 (PR feat/progress-fsrs). 볼륨 `study-data` | PVC `study-platform-data` |
| ~~LLM 채점 키~~ | 비용 $0 결정으로 없다. 로컬 모델 주소는 server 의 `STUDY_LLM_URL`·`STUDY_STT_URL` (위 **로컬 AI**) | k8s 는 호스트 GPU 가 없어 AI 기능을 켜지 않는다 |
| 대시보드 API (API.md §6) | `lib/content/source.ts` 에 함수를 옮기면 compose 는 그대로 | 그대로 |
