# STATUS

프로젝트 진행 상태의 정본. 계획은 `PLAN.md`, 규칙은 `CONTRACT.md`.

갱신: 2026-12-24 (CC, `chore/remove-lecture-pipeline`)

## 마일스톤

| M | 상태 | 근거 |
|---|---|---|
| M1 수집 기반 | ✅ 완료 | `ingest audit` 6/6 ok, MIT 4개 레포 md 355개, `link_only` 2개 0바이트, 강의 70편 manifest (공개 62, 비공개 8) |
| M2 콘텐츠 파이프라인 | 🟡 진행 중 | 아래 표. 강의 글과 그 근거 검증 파이프라인은 삭제했다 (주인 결정 2026-12-17·12-24: 강의 본문은 NotebookLM 으로 본다). 강의 기반 문항은 남는다 |
| M3 앱 MVP | 🟡 진행 중 | UI(`feat/ui-ag`, PR #4)·Rust API 서버(PR #7)·배포(PR #8)·웹이 서버 API 사용(PR #9)·FSRS 복습 상태 SQLite 저장(PR #10) 병합. 강의 화면은 삭제 (PR #88) |
| M4 AI 채점 + 공개 | ⏳ | |

## M2 완료 기준 대비

| 기준 (PLAN.md) | 상태 |
|---|---|
| boost-devs 에서 ≥200 문항 draft, 전부 `sourceId`·`roles` 보유 | ✅ 268개, `ingest check` 0 errors |
| (추가) jbee·gyoogle·jobhope (MIT) | ✅ 96개 (`extract_notes`, 주제 범위 안의 글만 150개 → 중복 54개 제외). 원문 오류 94곳(카드 50개)을 `pipeline/overrides/notes.yaml` 로 바로잡음. 사람 확인 대기 |
| CME295 1편 → 세그먼트 ≥5 + 문항 ≥10 | ✅ 세그먼트 9개 (YouTube 챕터, manifest), 서술형 문항 11개 (`cme295-2025au-l01-q01..11`) |
| (추가) Agent 직무 보강 시범 | ✅ CS329Z 1강 → 서술형 12개 (ai-agents 7, agent-tools-mcp 2, self-improving 2, llm-eval 1) |
| `link_only` 원문이 섞이면 빌드 실패 | ✅ `ingest check` 가 본문 600자 초과 시 error. CI 연결은 M3 레포 구성 후 |

## 남은 일

- [x] 시범 문항 검토 (2026-11-16): 말투 "~하세요" 통일, 조사 띄어쓰기 교정, Reflexion 중복(q04·q05)을 q05로 병합. 생성 지침에 규칙 3개 추가
- [x] `cs329z-2026au-l01-q04.md` 삭제 (q05에 병합됨. id는 재사용하지 않는다)
- [ ] 나머지 60편 문항 확대: **현 단계에서는 하지 않음** (사용자 결정 2026-11-16)
- [x] 계약 v2 (`chore/contract-v2`): AG의 꼬리질문·syllabus·slideUnits를 **선택 항목**으로 받고, `generation.by: notebooklm` 추가(검수는 CC·사람만), 복사 검사를 frontmatter 전체로 확대, 모의면접 삭제(사용자 승인)
- [x] AG: `cce35b3` 위로 rebase 완료. 남은 것: `chore/contract-v2`(`c9b1444`) 위로 다시 rebase (충돌 없음)
- [x] ~~**NotebookLM 강의 2편 검수 fail**~~ (2026-11-16): 강의 파일과 근거 검증 파이프라인을 모두 삭제해 종료 (주인 결정 2026-12-17·12-24)
- [x] 계약 보완 (`c9b1444`): `generation.sources` 필수, 슬라이드 번호는 실제 덱 쪽수 이내, 공유 노트북 URL만, draft 강의 콘텐츠는 UI에서 숨김
- [x] 파이프라인 보안 보강: summary_link 복사 검사 fail closed, 자막 경로의 id 검증, 업로더 불일치 차단
- [x] 채점 방식: **의미 일치로 확정** (사용자 2026-11-16). `mustHave`·`rubricKeywords` 는 영어 원어여도 한국어 답의 같은 개념을 인정한다
- [ ] concept 카드 268개의 `difficulty` 는 전부 자리표시자(`intermediate`). critic 또는 사람이 정한다
- [x] jbee·gyoogle·jobhope (MIT) 추출: 150개 draft
- [x] 노트 카드 1·2차 검수 (2026-11-20): codex `gpt-5.6-luna` 가 지적(high 148건, 중복 83건) → antigravity `claude-sonnet-5-5` 가 확인(치환 71건 채택, 61건 반려, drop 57건: boost 중복 48 + 노트 간 9) → CC가 치환문을 원문과 대조. 고친 카드 46개에는 본문 끝에 수정 표시가 붙는다
- [x] 검수 결과 보완 (2026-11-25): `gyoogle-os-002`(은행원 등)·`gyoogle-os-015`(데커·피터슨 등) 되살리고 교정, `gyoogle-db-002`·`gyoogle-ds-008` 치환 보완
- [x] algorithm 중복 17쌍 재대조 (2026-11-25): `jobhope-algo-009` 되살림, 유지 카드 11장 보강 + 꼬리질문 33개, 코드 결함 5건 수정 (`pipeline/overrides/interview.yaml`, 코드는 `tests/test_card_code.py` 로 실행)
- [x] 위 보강·꼬리질문 교차 검수 (2026-11-25): `gemini-4-argon`(현재는 사라진 모델) 2회, 지적 33건을 확인 후 반영. `review` 필드와 status 는 그대로 `draft`
- [ ] 위 보강·꼬리질문 사람 확인
- [ ] 노트 카드 검수 결과 사람 확인: `pipeline/overrides/notes.yaml` (drop·치환 목록)
- [x] ai-harness `review` role 고장 → 해결 (2026-12-02): policy 의 `gemini-4-argon` 이 사라져 `gemini-4-carbon` 으로 교체, `ai doctor` 정상, review 실호출 확인. 파이프라인은 호출 전에 `ai doctor` 를 돌린다
- [x] CI: `.githooks/pre-commit` (테스트 + `ingest check --require-transcripts` + `ingest gate`) + `.github/workflows/content.yml` (원격 생기면 동작). `core.hooksPath` 설정됨
- [x] M4 채점기 설계: `docs/GRADER.md`
- [ ] M4 평가 세트 132건 (AG 답안 초안 → 사람 라벨) → `lib/grader/` 순수 함수 → 모델 구성 확정
- [ ] 서술형 꼬리질문 3개씩: **추후** (사용자 결정 2026-11-16). algorithm 개념 카드 11장에는 먼저 달았다 (2026-11-25). CONTRACT §3 의 "기존 concept 카드에는 없다" 는 계약 변경 PR 에서 고쳐야 한다
- [ ] 비공개 CS329Z 6편: 공개되면 `ingest videos` 재실행으로 자동 편입
- [x] ~~강의 근거 검증 파이프라인~~: 삭제 (주인 결정 2026-12-24, NotebookLM 이 품질이 더 좋다). 코드·문서·작업 폴더를 지웠고, 이력은 git 과 PR #11~#13·#85·#87 에 있다

## 정보처리기사 필기 트랙 (eip, 2026-12-02~)

근거·설계: `docs/EIP_RESEARCH.md`. 계약: `CONTRACT.md` §3.2. 시험: 2027 1회 필기 2027-02-12~03-02 (출제기준 2027.1.1~2029.12.31).

- [x] PR 1 계약 (#18): roleId eip, examStandards·syllabusRefs, cardId, source kind original. 출제기준 원문 대조: 2026-12-31 Sentinel 이 Q-Net 출제기준 원문(mcrtrNo=1453)과 대조 완료, `verifiedAgainstOriginal: true`
- [x] PR 2 서버 mcq 채점 (#22): `POST /api/attempts`, `standard` 필터
- [x] PR 3 2과목 데이터베이스 구축 (#23): 개념 56 + 4지선다 88 (세세항목 55/55, `ingest eip-coverage`). SQL 문제 7개는 SQLite 로 실행 검증(`tests/test_eip_sql.py`). critic: Codex gpt-6.2-sol 2회(지적 115 → 반영 후 재검수 22, 전부 반영) + 보조로 Sonnet 1회. Gemini 는 타임아웃·쿼터 소진으로 못 돌림. draft(사람 확인 대기)
- [x] PR 4 mcq 풀이 UI·오답 시 Again 고정·eip 대시보드 (#24, 코드는 CC 작성, Codex 대행 재검토, 12-08 이후 AG 사후 확인)
- [x] PR 5a 4과목 정보시스템 구축관리 (#25): 개념 26 + 4지선다 48 (세세항목 26/26). critic Codex gpt-6.2-sol 2회(54건 → 6건 반영). draft
- [ ] PR 5b 3과목 프로그래밍 언어 활용: 개념 29 + 4지선다 60 (세세항목 29/29). C·Python 코드 문제는 실행, 계산 문제는 재계산으로 검증(`tests/test_eip_code.py`). critic Codex gpt-6.2-sol 2회(83건 → 5건 반영). draft
- [x] PR 5c 1과목 소프트웨어 개발 (#40): 개념 64 + 4지선다 107 (세세항목 64/64). 계산 문제(팬인·팬아웃, COCOMO, LOC, 순환 복잡도) 재계산 검증. critic Codex 1차 136건(133 반영) + 2차 P0/P1 7개 묶음(6건 반영). 요구사항·테스트 묶음 2차(2026-12-09, #51): agy gemini-4-carbon high, 지적 9건 → 7장 반영, 2건 기각(c037 에 이미 있음). draft
- [ ] 계약 PR AG 사후 확인(#27 hidden, examSpec 일반화 23b30c8, #42 interview-original, #21 금융 트랙, #20 overlay), 읽기 전용: **미완**. 2026-12-09 1회차는 diff 5건 한 번에 보내 agy 10분 print timeout(DEADLINE_EXCEEDED), 2회차는 3묶음으로 나눴으나 agy-gemini 429(Individual quota reached, 약 4시간 40분 뒤 리셋)로 전부 실패. 하네스가 Sonnet 으로 폴백하려는 것은 모두 끊었다(다른 계열 대체 금지). 쿼터 회복 뒤 3묶음(`#27+#42` / `23b30c8` / `#21+#20`)을 `--timeout 1800` 으로 다시 돌린다
- [x] PR 6 모의고사 (#26): 과목당 20문항 × 4, 120분 타이머, 과락·평균 판정. 공식 구성이 아니거나 미응답이 있으면 판정하지 않는다
- [ ] 출제 경향 자작 4지선다 40문항 (2026-12-17): 과목당 10문항, 빈출 세세항목에 배정. 기출 원문은 공개 repo 에 넣을 수 없어(EIP_RESEARCH §8) 경향만 본뜬 자작이고 출처는 `eip-original`("실제 기출 아님")이다. 초안 Codex gpt-6-luna → 1차 Gemini gemini-4-carbon(FAIL 14, 전부 반영, CC 가 4장 재작성) → 2차 Sonnet 11장·Codex sol 4장(Gemini 주간 한도 429, 코디네이터 결정). 정답 위치는 결정적으로 섞었다(①10 ②12 ③10 ④8). C 코드·계산 문제는 `test_eip_code.py` 로 실행·재계산 검증. `eip-ism-q058` 은 2차에서 두 번 FAIL(다른 시험 복원 문항과 구성 유사 지적)이라 검수 기록 없이 draft. 기출 원문·복원 수록은 계약 #89(비공개 오버레이) 뒤 출처 확보 대기
- [ ] 은행 수용 기준·약점 학습·합격 준비도 (2026-12-31, `feat/jeongcheogi-bank`, 미병합): `ingest eip-bank`(세세항목 ≥1·세부항목 ≥3·과목 ≥60·전체 ≥300, 근거 맵, 보류 목록) 통과 — 4지선다 356, 미달 0. 자작 14장 추가(Codex gpt-6.2-sol 4회 교차 검수). `/eip/weak`: 오답노트·세부항목 정답률·약점 우선 간격 반복·합격 준비도(최근 3회 각 평균 ≥70·전 과목 ≥50). 상세 `EIP_BANK.md`, 수치 `EIP_COVERAGE.md`

## 빅테크 기술면접 트랙 (interview, 2026-12-31~)

근거·계획: `docs/INTERVIEW_RESEARCH.md`. 계약: `CONTRACT.md` §3.6. 오너 결정 11개 확정(2026-12-31, item 102).

- [ ] F0 진단 보고서 (#94)
- [ ] F1 계약: `scopeRefs`·`coreAnswerKo`·`pitfalls`·`references`·`coding`, 범위 manifest(6영역 89주제), 토픽 `system-design`·`distributed-systems`, `ingest check` 규칙 (#95)
- [ ] F2 `ingest interview-coverage` + CI 보고 (#96)
- [ ] F3 서버: 새 필드 노출, 모의면접 API·출제·준비도 (#97)
- [ ] F4 web 카드 필드 `CardView.interview` (#99, #24·#89 선례)
- [ ] F5 모의면접·준비도 화면 `/interview` (#100, #24·#89 선례)
- [ ] 콘텐츠 34 PR (목표 296장)
  - [ ] SD 1/5 (`feat/interview-sd-1`): `sd-framework`·`sd-lb`·`sd-cache`·`sd-queue` 개념+서술 8장, Gemini+Codex 교차 리뷰
  - [ ] SD 2/5 (`feat/interview-sd-2`): `sd-ratelimit`·`sd-api`·`sd-storage`·`sd-observability` 개념+서술 8장, Gemini 3회(마지막은 반영 확인)+Codex 2회 교차 리뷰
  - [ ] SD 3/5 (`feat/interview-sd-3`): 범위 8주제 보강(DNS·CDN·API 버전·장애 대응 개념 4 + 가용성·적체·재시도 증폭·로그 계층화 서술 4) 8장, Gemini 2회+Codex 2회 교차 리뷰

## 운영 메모

- 원본 자막 62편: `~/.cache/study-platform/raw/yt/` (전부 yt-dlp, 직접 올린 자막 59 / 자동 3). repo 밖이며 commit 대상이 아니다.
- Defuddle 대체 경로는 CS329Z 1강에서 실측 검증: 챕터 14개 일치, 시작 시각 오차 ≤1초.
