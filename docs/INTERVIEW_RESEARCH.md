# 빅테크 기술 직무면접 트랙: 1단계 진단

작성: 2026-12-31 (CC, 오너 요청 · Atlas 경유). 기준 커밋: `origin/main` `b559ddf`. 이 단계에서는 코드·카드를 고치지 않았다.
목표: 주인이 이 플랫폼만으로 빅테크 기술 직무면접(ML/AI Engineer, Research Engineer)을 통과할 기술 전문성을 갖춘다. 범위는 코딩(DSA), CS 기초(OS·네트워크·DB·분산), 시스템 디자인, ML 기초, ML 시스템 디자인, LLM/에이전트다. 행동면접은 범위 밖이다.
선행 문서: `docs/MLE_RESEARCH.md`(2026-12-07, MLE 한정 1단계). 이 문서는 범위를 6영역으로 넓히고 수용 기준과 모의면접을 더한다.

표기 규칙 (`MLE_RESEARCH.md` 와 같다)
- **[집계]**: 기준 커밋의 `content/questions/` 를 스크립트로 센 값. 시험 트랙(`eip-*`)과 비공개 오버레이는 뺐다.
- **[확인]**: 공개 페이지를 2026-12-31 에 직접 열어 본문을 확인했다.
- **[판단]**: 내 판단. 근거를 같이 적었다.

---

## 0. 결론 요약

1. **수용 기준을 충족하는 카드는 0장이다** [집계]. 기준은 질문, 30초 핵심 답, 깊은 답, 꼬리질문 2개 이상, 흔한 오답/함정, 근거 출처다. 스키마에 `30초 핵심 답`·`함정`·`근거 출처` 필드가 없다. 그래서 카드마다 이 세 칸이 비어 있다. 자체 제작 카드 47장은 본문에 URL 이 하나도 없다. 꼬리질문 3개와 교차 검수 pass 를 모두 가진 '근접' 카드는 84장이다(ML 기초 47, ML 시스템 디자인 20, LLM 17).
2. **빈 영역은 분산 시스템(0장)과 시스템 디자인(6장)이다.** 범위 표 89개 주제 중 17개가 0장이고, 23개가 1~2장이다(§2.4). Amazon 은 공식 가이드에서 시스템 디자인 질문을 "최소 1개" 예고한다. Meta 도 공식 가이드에서 설계 면접을 정규 라운드로 둔다(§2.1).
3. **카드 수가 많은 곳은 출처가 낡았다.** CS 기초 90장, 코딩 55장, Python 80장은 거의 다 한국어 면접 레포 추출본이다. 형태는 "~에 대해 설명하세요" 이고, CS 기초 카드는 꼬리질문이 0개다. 이 카드들을 고쳐 쓸지 새로 쓸지는 §3.1 에 영역별로 적었다.
4. **모의면접은 2026-11-16 주인 결정으로 범위에서 빠졌다**(CONTRACT §4 끝, PLAN 비범위). 이번 요청은 그 결정을 되돌린다. 먼저 명시적인 승인이 있어야 한다(§4 결정 1).
5. **학습 기능 중 FSRS 복습, 자가평가 1–4, rubric 자가 채점, 꼬리질문 자가 점검은 이미 있다.** 모의면접·타이머(면접용)·준비도 지표는 없다. 타이머는 정처기 모의고사(`components/eip/mock-exam.tsx`)에만 있다. 자가평가 1–4 는 서버 `review_log`(SQLite)에 이미 쌓인다. 그래서 준비도 지표는 새 테이블 하나와 순수 함수로 만들 수 있다(§3.3).
6. **공용 계약 변경은 필요하다.** `content/schema.json`, `CONTRACT.md`, `topics.yaml` 에 주제 2개를 더해야 한다. UI 공용 컴포넌트(`components/ui/*`)는 바꿀 필요가 없다. 카드 화면 2개(`concept-card-body`, `quiz-card-body`)는 새 필드를 보여 주도록 고쳐야 한다. 정처기 모의고사의 타이머는 재사용하지 않는다. 그 파일은 Newton 담당 트랙이라 건드리지 않고, 면접용 훅을 따로 만든다(§3.6).
7. **2단계 작업량은 약 296장이다**(영역별 max(40, 주제 수×3) 의 합). 기존 카드를 고쳐 쓰는 것이 약 140장, 새로 쓰는 것이 약 156장이다. 교차 검수 비용은 #86 실측(13장에 약 14점)으로 약 320점, 재검수를 더하면 약 400점이다. Gemini 주간 한도 500 의 80% 라 검수 예산이 병목이다(§3.7, §4 결정 8).

---

## 1. 현재 면접 카드 현황 [집계]

### 1.1 총계

| 항목 | 값 |
|---|---|
| 면접 카드(시험 트랙 제외) | 529장. 숨김 27, **노출 502** |
| 유형 | concept 436 · open 45 · mcq 48 (mcq 는 전부 CS329Z 강의 파생) |
| 상태 | draft 433 · reviewed 96 (reviewed 는 전부 CS329Z, 주인 위임 기계 교차 검수 2026-12-10) · published 0 |
| 출처 | boost-devs 268 · CS329Z 107 · interview-original 47 · gyoogle 45 · jobhope 27 · jbee 24 · CME295 11 |
| 꼬리질문 | 3개짜리 114장, 없음 415장 (스키마가 정확히 3개를 강제한다) |
| rubric | open 45장만 있다 (`mustHave`·`criteria`·`deductions`·`modelAnswerKo ≤1500자`) |
| `review` 기록 | 184장 (pass 기준. 알고리즘 꼬리질문 33개는 검수했지만 기록하지 않았다, STATUS) |
| 난이도 | intermediate 470 · basic 32 · advanced 27. 추출기 기본값이라 신호로 쓸 수 없다 |

### 1.2 토픽별 (노출 / 숨김)

| 토픽 | 노출 | 숨김 | concept | open | mcq | 꼬리질문 3 | 검수 pass |
|---|---:|---:|---:|---:|---:|---:|---:|
| python | 80 | 0 | 80 | 0 | 0 | 0 | 0 |
| cs329z | 96 | 0 | 48 | 0 | 48 | 0 | 96 |
| network | 46 | 0 | 46 | 0 | 0 | 0 | 0 |
| deep-learning | 45 | 8 | 40 | 5 | 0 | 25 | 27 |
| statistics-math | 37 | 0 | 36 | 1 | 0 | 6 | 2 |
| algorithm | 36 | 2 | 36 | 0 | 0 | 20 | 0 |
| operating-system | 34 | 0 | 34 | 0 | 0 | 0 | 0 |
| machine-learning | 33 | 2 | 32 | 1 | 0 | 22 | 22 |
| ml-systems | 24 | 0 | 10 | 14 | 0 | 24 | 24 |
| data-structure | 19 | 15 | 19 | 0 | 0 | 3 | 0 |
| data-engineering-sql | 19 | 0 | 19 | 0 | 0 | 0 | 0 |
| llm-training-eval | 10 | 0 | 3 | 7 | 0 | 7 | 7 |
| ai-agents | 7 | 0 | 0 | 7 | 0 | 0 | 0 |
| transformers-llm | 7 | 0 | 2 | 5 | 0 | 2 | 2 |
| rag-retrieval | 4 | 0 | 2 | 2 | 0 | 4 | 4 |
| agent-tools-mcp | 2 | 0 | 0 | 2 | 0 | 0 | 0 |
| linear-algebra | 2 | 0 | 2 | 0 | 0 | 0 | 0 |
| self-improving-agents | 1 | 0 | 0 | 1 | 0 | 0 | 0 |

- 시스템 디자인·분산 시스템을 받는 토픽이 `topics.yaml` 에 없다. 로드 밸런싱 카드 2장은 `network` 에, NoSQL·Redis 카드 4장은 `data-engineering-sql` 에 있다.

### 1.3 숨김 카드 27장 (CONTRACT §3 `hidden`, 결정은 전부 사람)

| 묶음 | 카드 | 사유 |
|---|---|---|
| 정의형 키워드 카드 (2026-12-02·12-07) | boost-ds 15장(`linked list`·`stack`·`heap` 등), boost-algo-013·015, boost-ml-025 | 한 줄 정의뿐이거나 질문형 카드와 겹친다 |
| 면접 가치 없음 (2026-12-07) | boost-dl-009(볼츠만 머신), boost-dl-036~040·042·043 | 줄 수·시간을 묻는 잡담, 문맥 의존, 의도 불명 |
| P0 잔존 (2026-12-14, #82·#84) | boost-ml-028 | Codex 재검수에서 새 P0 2건이 나왔다. 고친 뒤 재검수를 통과해야 숨김을 푼다 |

### 1.4 카드 스키마 (수용 기준 대비)

| 수용 기준 | 지금 스키마 | 상태 |
|---|---|---|
| 질문 | 본문 `## 문제` (필수) | 있음 |
| 30초 핵심 답 | 없음 | **없음** |
| 깊은 답 | concept: `## 해설`. open: `rubric.modelAnswerKo` (≤1500자). open 의 `## 해설` 은 화면에 나오지 않는다(MLE_RESEARCH §3.2 PR 6) | 있음. 다만 시스템 디자인 답으로는 1500자가 짧다 |
| 꼬리질문 2개 이상 | `followUps` 선택. 넣으면 **정확히 3개**(스키마 `minItems/maxItems: 3`, API 타입이 3-튜플) | 있음. 3개면 기준을 넘는다 |
| 흔한 오답/함정 | 없음. open 의 `rubric.deductions` 가 감점 항목으로 일부 대신한다. 본문에 '함정' 이 나오는 카드는 7장뿐이다 | **없음** |
| 근거 출처 | 카드 단위 출처는 `sourceId` → 출처 배지(레포·강의 URL)뿐이다. 주장별 근거 링크가 없고, 자체 제작 47장은 본문에 URL 이 0개다 | **없음** |
| 채점 기준 | open 만 `rubric`. 스키마는 concept 에 `rubric` 을 금지하지 않는다(쓴 카드는 0장) | 일부 |
| 템플릿(시스템 디자인) | 없음. `io-mlsd-q*` 는 rubric 항목으로 요구사항·설계를 묻지만 형식이 강제되지 않는다 | **없음** |

### 1.5 학습 기능 위치

| 기능 | 상태 | 위치 |
|---|---|---|
| 간격 반복 (FSRS-5) | 있음. 서버가 스케줄한다 | `server/src/review/{fsrs,db,http}.rs`, SQLite `review_card`·`review_log`, `POST /api/review/{id}`, `GET /api/review/queue·stats` (API.md §4) |
| 복습 큐 화면 | 있음. role 필터 | `app/review/page.tsx`, `components/review/review-queue-view.tsx` |
| 자가평가 1–4 | 있음. `review_log.rating` 에 시각과 함께 저장된다 | `components/questions/self-rating.tsx`, `review-rating.tsx` |
| rubric 자가 채점 | 있음. **저장하지 않는다**(FSRS 평점 제안용) | `lib/content/self-grade.ts`, `components/questions/rubric-self-grade.tsx` |
| 꼬리질문 자가 점검 | 있음 (채점 없음) | `components/questions/follow-up-self-check.tsx` |
| 객관식 결정 채점 | 있음 (mcq 만) | `server/src/attempts.rs`, `POST /api/attempts` |
| 서술형 모델 채점 | 설계만 있음 (M4, 평가 세트 대기) | `docs/GRADER.md` |
| 타이머 | **정처기 모의고사에만** 있다 (120분, 자동 제출) | `components/eip/mock-exam.tsx` (Newton 담당 트랙, 건드리지 않는다) |
| 모의면접 | **없음**. 2026-11-16 범위에서 뺐다 | CONTRACT §4 끝 "모의 면접(`MockInterview`, `MockReport`)은 범위에서 뺐다", PLAN 비범위 |
| 준비도 지표 | **없음**. 직무 대시보드는 토픽 가중치와 카드 수만 보인다 | `app/roles/[roleId]/page.tsx`, `components/dashboard/role-dashboard-view.tsx` |

### 1.6 교차 검수 경로

- **xreview 는 더 이상 없다.** `pipeline/study_pipeline/lecture/xreview.py`(강의 문장 원장 교차 검수, 캐시 키 `stdin-utf8@1`, #83)는 #93 에서 강의 파이프라인과 함께 지웠다. 저장소에서 `xreview` 로 검색되는 것은 0건이다. 되살리지 않는다(#88·#93 주인 결정).
- **현재 카드 교차 검수는 수동 위임 + 스키마 강제다.**
  1. 검수자를 호출한다. ai-harness `ai review`(`review` role, `antigravity/gemini-4-carbon` high) 또는 `codex exec` 직접 호출(`gpt-6.2-sol`)이다. 다른 계열 폴백은 래퍼가 끊는다(#81·#86).
  2. 지적은 소유자가 하나씩 확인해 반영한다.
  3. pass 면 `review{by, model, verdict, reasons, at}` 를 기록한다. 추출 카드는 `pipeline/overrides/*.yaml` 에 기록하고 재추출로 카드에 복사한다. 둘의 일치는 `test_hidden.py` 가 검사한다.
  4. 기계 검사가 두 가지 있다. 스키마 `reviewGate` 가 검수 없는 승격, fail 승격, `generation.by == review.by` 를 막는다. `ingest check` 는 모델 계열(openai/anthropic/google)이 같은 검수를 막는다(`test_review_family.py`).
- **#81~#86 에서 얻은 규칙.** 2단계에서도 그대로 쓴다.
  - 부분 수정이 반복 지적의 주원인이었다. 그래서 지적 하나를 고칠 때 같은 주장을 카드 전체(모범답안·루브릭·힌트·꼬리질문·보강)에서 찾아 함께 고친다(#82).
  - P0 가 남은 카드는 지우지 않고 `hidden` 으로 숨긴다. 재검수를 통과하면 숨김을 푼다(#82·#84).
  - override `author` 가 Gemini 인 꼬리질문은 Gemini 가 검수하면 자기 검수가 된다. `generation.by` 가 추출기라 스키마가 이를 못 막는다(#81). 2단계 신규 카드는 생성 모델을 카드에 정확히 적어 이 구멍을 피한다.
  - 검수자 한 번에 카드 8~10장, 꼬리질문 24~30개를 넘기지 않는다(MLE_RESEARCH §3.2).

---

## 2. 빅테크 기술면접 범위 표

### 2.1 출처 (2026-12-31 열람)

| 출처 | 확인한 내용 | 등급 |
|---|---|---|
| Meta, *Software Engineer Full Loop Interview Guide* (PDF, https://www.metacareers.com/swe-prep-onsite 에서 링크) | 루프는 45분 면접 4~6회이고 Coding·Design·Behavioral 로 이뤄진다. 코딩은 약 40분에 2문제를 푼다. 평가 축은 Communication·Problem solving·Coding·Verification 이다. 원문: "We do not ask dynamic programming questions". 자료구조로 "array, stack (or queues), hashtable, trees (…binary search trees), graphs, and heaps" 를 든다. 설계 면접은 Systems Design("distributed systems, scalability, performance and efficiency")과 Product Architectural Design("API design, usability")으로 나뉜다. 설계 평가 축은 Problem navigation·Solution design·Technical excellence(의존성·트레이드오프·위험)·Technical communication 이다 | [확인] 공식 |
| Amazon, SDE II Interview Prep (https://www.amazon.jobs/content/en/how-we-hire/sde-ii-interview-prep → https://atoz.amazon/en-us/jobs/hiring-process/interview-prep/software-development-engineer-ii) | "Expect at least one question on software systems design". 확장 개념으로 "caching, load balancing, non-relational databases, microservices, and sharding" 과 "distributed systems, SOA, and n-tiered software architecture" 를 든다. 코딩은 의사코드가 아닌 실행 가능한 코드를 요구하고, "Big O Notation: … in almost all your interview questions" 라고 적었다. 자료구조로 "trees, hash maps, lists, arrays, and queues" 를, 알고리즘으로 "traversals, divide and conquer, … breadth-first search vs. depth-first search" 를 든다 | [확인] 공식 |
| Google Careers, How we hire / Interview tips (https://www.google.com/about/careers/applications/how-we-hire/) | 본문이 JS 렌더링이라 내용을 받지 못했다 | 미확인 |
| Tech Interview Handbook, Algorithms study cheatsheet (https://www.techinterviewhandbook.org/algorithms/study-cheatsheet/) | 묶음 4개다. Basics(Array, String, Hash table, Recursion, Sorting and searching), Data structures(Matrix, Linked list, Queue, Stack, Interval), Advanced(Tree, Graph, Heap, Trie), Additional(Dynamic programming, Binary, Math, Geometry) | [확인] 커리큘럼 |
| donnemartin/system-design-primer (https://github.com/donnemartin/system-design-primer) | 색인: Performance vs scalability, Latency vs throughput, Availability vs consistency, Consistency/Availability patterns, DNS, CDN, Load balancer, Reverse proxy, Application layer, Database, Cache, Asynchronism, Communication, Security | [확인] 커리큘럼 |
| MIT 6.5840 Distributed Systems, Spring 2026 (https://pdos.csail.mit.edu/6.824/schedule.html) | RPC and Threads, GFS, Paxos, Raft, Consistency and Linearizability, Zookeeper, Distributed Transactions, Spanner, Chain Replication, Optimistic Concurrency Control, Memcached at Facebook, Byzantine Fault Tolerance | [확인] 커리큘럼 |
| OSTEP (https://pages.cs.wisc.edu/~remzi/OSTEP/) | 세 부분: Virtualization, Concurrency, Persistence | [확인] 교재 |
| Chip Huyen, *Machine Learning Interviews* (https://huyenchip.com/ml-interviews-book/) | Part II: 5. Math(대수·미적분, 확률·통계), 6. CS(알고리즘, 복잡도·수치해석, 데이터·자료구조), 7. ML workflows(기초, 샘플링·학습 데이터, 목적함수·지표·평가), 8. ML algorithms(고전 ML, 딥러닝 아키텍처, 신경망 학습) | [확인] 커리큘럼 |
| Stanford CS329S ML Systems Design (https://stanford-cs329s.github.io/syllabus.html) | ML production, ML·데이터 시스템 기초, Training Data, Feature engineering, Model selection·training, Offline evaluation, Deployment, 장애 진단·분포 이동·모니터링, ML Infrastructure·Platform | [확인] 커리큘럼 |
| Stanford CS336 Language Modeling from Scratch, Spring 2026 (https://cs336.stanford.edu/) | Tokenization, resource accounting(FLOPs, memory, arithmetic intensity), Architectures, Attention alternatives·MoE, GPUs·TPUs, Kernels·Triton, Parallelism, Scaling laws, Inference, Evaluation, Data(filtering·dedup·mixing), Mid/post-training(SFT/RLHF), RLVR | [확인] 커리큘럼. Research Engineer 의 깊이 기준 |
| *How To Scale Your Model* (https://jax-ml.github.io/scaling-book/) | Rooflines, Sharded Matmuls, Transformers, Training, Inference, Serving, Profiling, GPUs | [확인] Research Engineer 심화 |
| Anthropic, *Building effective agents* (https://www.anthropic.com/engineering/building-effective-agents) | 워크플로 패턴: prompt chaining, routing, parallelization, orchestrator-workers, evaluator-optimizer. 그리고 자율 에이전트 | [확인] |
| OWASP Top 10 for LLM Applications (https://genai.owasp.org/llm-top-10/) | Prompt Injection 등 LLM 응용 위험 목록 | [확인] |
| MLE_RESEARCH §2.1 의 2차·후기 자료 (Prepfully, Glassdoor) | ML 디자인 라운드, ML 코딩(어텐션 구현·샘플링 구현) | [후기] 주제 범위 판단에만 쓴다 |

- CMU 15-445 DB 강의 일정 페이지(https://15445.courses.cs.cmu.edu/)는 두 번 다 시간 초과였다. DB 주제는 system-design-primer 의 Database 절, Amazon 공식 가이드의 "non-relational databases, sharding", 내 판단으로 정했다.
- 문항·해설 원문은 어디에서도 옮기지 않는다(CONTRACT §3.3). 위 자료는 주제 범위를 정하는 데만 썼다.
- **반론 검토 (Meta 는 DP 를 묻지 않는다).** 공식 근거로는 DP 를 빼는 쪽이 더 강하다. Meta 는 명시적으로 제외했고, Amazon 가이드는 DP 를 이름으로 들지 않는다(traversals, divide and conquer, BFS vs DFS). DP 를 넣는 근거는 TIH 커리큘럼과 Google(공식 페이지 미확인)뿐이다. 그래서 DP 는 최소치 3장만 두고, 공식 가이드가 공통으로 드는 해시·트리·그래프·힙·스택/큐를 더 두껍게 쓴다 [판단].

### 2.2 범위 표 만드는 법

- 영역 6개 = 요청 범위. CS 기초는 하위 4개(OS·네트워크·DB·분산)로 나눠 적었다. 수용 기준의 "영역별 40장" 은 CS 기초 전체에 적용한다 [판단, §4 결정 4].
- 주제(행)는 §2.1 출처의 목차·색인에서 왔다. 같은 개념은 한 행으로 합쳤다. 예: TIH 의 Interval + 그리디 → `c-greedy-interval`.
- **커버리지 집계 방법**: 노출 카드 502장의 `## 문제` 문장에 정규식 분류기를 적용했다. 카드의 `topicId` 로 후보 영역을 좁힌 뒤, 주제 목록 순서대로 처음 일치하는 **주제 하나에만** 셌다(보수적 단일 라벨). 분류 실패는 11장이다(SMTP, client vs server, CS329Z 추출 과제 등). Python 80장과 행동형 2장은 범위 밖으로 따로 셌다. 정규식 근사이므로 주제별로 ±1~2장 오차가 있을 수 있다. 2단계에서는 카드에 `scopeRefs` 를 직접 달아 이 근사를 없앤다(§3.2).
- 열 설명: **카드** = mcq 를 뺀 노출 카드 수다. mcq 는 모의면접(구술형)에 맞지 않아 따로 적었다. **근접** = 꼬리질문 3개와 교차 검수 pass 를 모두 가진 카드다. **≥3** = 수용 기준(주제당 3장 이상, 지금 필드 기준은 무시)을 카드 수로만 본 판정이다.

### 2.3 주제별 커버리지 [집계]


**코딩(DSA)**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `c-shortest-mst` | 최단 경로·MST | 8 | 0 | 5 | 0 | 0 | ✅ |
| `c-graph` | 그래프 탐색(BFS·DFS·위상 정렬·Union-Find) | 3 | 0 | 3 | 0 | 0 | ✅ |
| `c-trie` | 트라이 | 1 | 0 | 0 | 0 | 0 | ❌ |
| `c-heap` | 힙·우선순위 큐(top-k) | 2 | 0 | 1 | 0 | 0 | ❌ |
| `c-tree` | 트리·BST·순회 | 7 | 0 | 1 | 0 | 0 | ✅ |
| `c-linkedlist` | 연결 리스트 | 2 | 0 | 0 | 0 | 0 | ❌ |
| `c-stack-queue` | 스택·큐·단조 스택 | 6 | 0 | 1 | 0 | 0 | ✅ |
| `c-two-pointer` | 투 포인터·슬라이딩 윈도우 | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `c-binary-search` | 이분 탐색 | 1 | 0 | 0 | 0 | 0 | ❌ |
| `c-dp` | 동적 계획법 | 3 | 0 | 2 | 0 | 0 | ✅ |
| `c-greedy-interval` | 그리디·구간 | 1 | 0 | 1 | 0 | 0 | ❌ |
| `c-backtracking` | 재귀·백트래킹·조합 | 2 | 0 | 0 | 0 | 0 | ❌ |
| `c-bit` | 비트 조작 | 1 | 0 | 0 | 0 | 0 | ❌ |
| `c-math` | 수학(소수·GCD·난수) | 2 | 0 | 0 | 0 | 0 | ❌ |
| `c-sort` | 정렬 | 9 | 0 | 7 | 0 | 0 | ✅ |
| `c-array-hash` | 배열·해시 맵 | 5 | 0 | 1 | 0 | 0 | ✅ |
| `c-complexity` | 복잡도 분석 | 2 | 0 | 1 | 0 | 0 | ❌ |

**CS: 운영체제**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `os-async` | 동기/비동기·동시성 vs 병렬성 | 3 | 0 | 0 | 0 | 0 | ✅ |
| `os-sync` | 동기화·데드락 | 7 | 0 | 0 | 0 | 0 | ✅ |
| `os-sched` | CPU 스케줄링 | 4 | 0 | 0 | 0 | 0 | ✅ |
| `os-process-thread` | 프로세스·스레드·컨텍스트 스위칭·IPC | 10 | 0 | 0 | 0 | 0 | ✅ |
| `os-memory` | 메모리·가상 메모리·페이징 | 9 | 0 | 0 | 0 | 0 | ✅ |
| `os-io-fs` | I/O·파일 시스템·인터럽트 | 3 | 0 | 0 | 0 | 0 | ✅ |

**CS: 네트워크**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `net-tls` | HTTPS·TLS·암호(대칭·공개키) | 4 | 0 | 0 | 0 | 0 | ✅ |
| `net-tcp-udp` | TCP·UDP·흐름/혼잡 제어 | 11 | 0 | 0 | 0 | 0 | ✅ |
| `net-layers` | 계층 모델(OSI·TCP/IP) | 6 | 0 | 0 | 0 | 0 | ✅ |
| `net-http` | HTTP·REST·쿠키/세션·CORS·WebSocket | 6 | 0 | 0 | 0 | 0 | ✅ |
| `net-dns-flow` | DNS·URL 입력 후 흐름 | 3 | 0 | 0 | 0 | 0 | ✅ |
| `net-ip-routing` | IP·라우팅·서브넷 | 7 | 0 | 0 | 0 | 0 | ✅ |
| `net-socket` | 소켓·포트 | 2 | 0 | 0 | 0 | 0 | ❌ |

**CS: 데이터베이스**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `db-txn` | 트랜잭션·ACID·격리 수준 | 3 | 0 | 0 | 0 | 0 | ✅ |
| `db-concurrency` | 동시성 제어(락·MVCC) | 1 | 0 | 0 | 0 | 0 | ❌ |
| `db-index` | 인덱스·B+트리 | 1 | 0 | 0 | 0 | 0 | ❌ |
| `db-model` | 정규화·키·이상 현상 | 3 | 0 | 0 | 0 | 0 | ✅ |
| `db-sql` | SQL·조인·윈도 함수 | 7 | 0 | 0 | 0 | 0 | ✅ |
| `db-exec` | 쿼리 실행·옵티마이저·저장 엔진(LSM vs B-tree) | 0 | 0 | 0 | 0 | 0 | ❌ 0 |

**CS: 분산 시스템**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `dist-replication` | 복제·리더 선출 | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `dist-partition` | 파티셔닝·샤딩·consistent hashing | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `dist-consensus` | 합의(Raft·Paxos) | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `dist-consistency` | CAP·일관성 모델 | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `dist-txn` | 분산 트랜잭션(2PC·Saga) | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `dist-time` | 시계·순서(Lamport·벡터 시계) | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `dist-batch-stream` | 배치·스트림 처리(MapReduce·Spark) | 0 | 0 | 0 | 0 | 0 | ❌ 0 |

**시스템 디자인**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `sd-framework` | 요구사항 정리·규모 추정(back-of-envelope) | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `sd-lb` | 로드 밸런싱·DNS 라운드 로빈 | 2 | 0 | 0 | 0 | 0 | ❌ |
| `sd-cache` | 캐싱 전략·CDN | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `sd-queue` | 메시지 큐·비동기 처리 | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `sd-ratelimit` | Rate limiting | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `sd-api` | API 설계·멱등성 | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `sd-storage` | 저장소 선택(SQL vs NoSQL·객체 저장소) | 4 | 0 | 0 | 0 | 0 | ✅ |
| `sd-observability` | 관측성·SLO·장애 대응 | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `sd-cases` | 고전 설계 사례(URL 단축·피드·채팅·알림·자동완성·파일 저장) | 0 | 0 | 0 | 0 | 0 | ❌ 0 |

**ML 기초**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `ml-coding` | ML 코딩 구현(numpy·PyTorch) | 4 | 0 | 4 | 4 | 4 | ✅ |
| `ml-linalg` | 선형대수 | 3 | 0 | 0 | 0 | 0 | ✅ |
| `ml-optim` | 최적화(GD·Newton·옵티마이저·학습률) | 11 | 0 | 6 | 6 | 6 | ✅ |
| `ml-eval` | 평가 지표·교차검증·불균형 | 9 | 0 | 6 | 6 | 6 | ✅ |
| `ml-biasvar` | 편향-분산·과적합·정규화(L1/L2·드롭아웃) | 6 | 0 | 5 | 5 | 5 | ✅ |
| `dl-norm` | 정규화층(BN·LN) | 4 | 0 | 1 | 2 | 1 | ✅ |
| `ml-prob` | 확률·분포·정보 이론 | 20 | 0 | 6 | 2 | 2 | ✅ |
| `ml-stat` | 추정·검정·실험 통계(MLE/MAP·p-value·검정력) | 16 | 0 | 0 | 0 | 0 | ✅ |
| `ml-linear` | 선형·로지스틱 회귀 | 1 | 0 | 1 | 1 | 1 | ❌ |
| `ml-trees` | 결정 트리·앙상블(배깅·부스팅) | 3 | 0 | 3 | 3 | 3 | ✅ |
| `ml-unsup` | 비지도·차원 축소(k-means·PCA) | 7 | 0 | 5 | 5 | 5 | ✅ |
| `ml-classic` | 기타 고전 모델(SVM·NB·연관 규칙) | 1 | 0 | 0 | 0 | 0 | ❌ |
| `dl-basics` | 신경망 기초(역전파·활성화·초기화·손실) | 16 | 0 | 7 | 7 | 7 | ✅ |
| `dl-arch` | 아키텍처(CNN·RNN·오토인코더·생성 모델) | 1 | 0 | 1 | 1 | 1 | ❌ |
| `dl-training` | 학습 실전(하이퍼파라미터·디버깅·정밀도·분산 학습) | 8 | 0 | 6 | 7 | 6 | ✅ |

**ML 시스템 디자인**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `mlsd-framework` | 설계 절차·문제 정의·지표 연결 | 1 | 0 | 1 | 1 | 1 | ❌ |
| `mlsd-eval` | 오프라인↔온라인 평가·A/B 테스트 | 5 | 0 | 5 | 5 | 5 | ✅ |
| `mlsd-deploy` | 배포·재학습·재현성 | 3 | 0 | 3 | 3 | 3 | ✅ |
| `mlsd-monitor` | 모니터링·데이터 드리프트 | 1 | 0 | 1 | 1 | 1 | ❌ |
| `mlsd-feature` | 피처·학습-서빙 스큐 | 2 | 0 | 2 | 2 | 2 | ❌ |
| `mlsd-data-label` | 데이터·라벨·샘플링 | 4 | 0 | 4 | 4 | 4 | ✅ |
| `mlsd-retrieval-rank` | 후보 생성→랭킹(다단계·투 타워) | 1 | 0 | 1 | 1 | 1 | ❌ |
| `mlsd-cases` | 설계 사례(추천·검색·광고 CTR·사기·유해·PYMK·이탈) | 3 | 0 | 3 | 3 | 3 | ✅ |

**LLM·에이전트**

| 주제 id | 주제 | 카드 | mcq | 꼬리질문 3 | 검수 pass | 근접 | ≥3 |
|---|---|---:|---:|---:|---:|---:|:-:|
| `llm-rag` | RAG·검색·임베딩 | 8 | 3 | 6 | 11 | 6 | ✅ |
| `llm-safety` | 안전·가드레일·프롬프트 인젝션 | 1 | 1 | 1 | 2 | 1 | ❌ |
| `agent-tools` | 도구 호출·MCP | 8 | 6 | 0 | 12 | 0 | ✅ |
| `agent-self-improve` | 자기개선·검증(Reflexion 등) | 4 | 3 | 0 | 6 | 0 | ✅ |
| `agent-memory` | 에이전트 메모리·컨텍스트 관리 | 6 | 2 | 1 | 6 | 1 | ✅ |
| `llm-align` | 정렬(RLHF·DPO) | 3 | 2 | 2 | 5 | 2 | ✅ |
| `llm-finetune` | 파인튜닝·PEFT(SFT·LoRA) | 1 | 1 | 0 | 2 | 0 | ❌ |
| `llm-scale` | 대규모 학습·GPU·병렬화·자원 산정 | 0 | 0 | 0 | 0 | 0 | ❌ 0 |
| `llm-inference` | 추론·서빙 최적화(KV 캐시·배칭·양자화·추측 디코딩) | 4 | 0 | 3 | 4 | 3 | ✅ |
| `llm-eval` | LLM·에이전트 평가(지표·LLM-judge·오염) | 15 | 7 | 2 | 20 | 2 | ✅ |
| `llm-prompt` | 프롬프트·추론 기법(CoT·ReAct) | 5 | 5 | 0 | 8 | 0 | ✅ |
| `llm-transformer` | 트랜스포머·어텐션 | 6 | 1 | 2 | 3 | 2 | ✅ |
| `llm-pretrain` | 토크나이저·사전학습·스케일링 | 7 | 2 | 0 | 5 | 0 | ✅ |
| `agent-design` | 에이전트 구조(루프·계획·워크플로 vs 에이전트·멀티에이전트) | 16 | 11 | 0 | 24 | 0 | ✅ |

영역 합계 (mcq 제외):

| 영역 | 주제 수 | 카드 | 근접 | 0장 주제 | 1~2장 주제 | 2단계 목표 = max(40, 주제×3) |
|---|---:|---:|---:|---:|---:|---:|
| 코딩(DSA) | 17 | 55 | 0 | 1 | 9 | 51 |
| CS 기초 (OS 6 · 네트워크 7 · DB 6 · 분산 7) | 26 | 90 | 0 | 8 | 3 | 78 |
| 시스템 디자인 | 9 | 6 | 0 | 7 | 1 | 40 |
| ML 기초 | 15 | 110 | 47 | 0 | 3 | 45 |
| ML 시스템 디자인 | 8 | 20 | 20 | 0 | 4 | 40 |
| LLM·에이전트 | 14 | 84 (+mcq 44) | 17 | 1 | 2 | 42 |
| **합계** | **89** | **365** | **84** | **17** | **22** | **296** |
| 범위 밖: Python 80 · 행동형 2 · 분류 실패 11 | | | | | | |

### 2.4 0장 주제 (17개)

| 영역 | 주제 |
|---|---|
| 코딩 | `c-two-pointer` 투 포인터·슬라이딩 윈도우 |
| CS: DB | `db-exec` 쿼리 실행·옵티마이저·저장 엔진(LSM vs B-tree) |
| CS: 분산 | `dist-replication` 복제·리더 선출, `dist-partition` 파티셔닝·샤딩·consistent hashing, `dist-consensus` Raft·Paxos, `dist-consistency` CAP·일관성 모델, `dist-txn` 2PC·Saga, `dist-time` Lamport·벡터 시계, `dist-batch-stream` MapReduce·스트림 처리 |
| 시스템 디자인 | `sd-framework` 요구사항·규모 추정, `sd-cache` 캐싱·CDN, `sd-queue` 메시지 큐, `sd-ratelimit` rate limiting, `sd-api` API 설계·멱등성, `sd-observability` 관측성·SLO, `sd-cases` 고전 설계 사례 |
| LLM | `llm-scale` 대규모 학습·GPU·병렬화·자원 산정 (Research Engineer 핵심, CS336·scaling book) |

1~2장 주제(22개): 코딩 9(트라이, 힙, 연결 리스트, 이분 탐색, 그리디·구간, 백트래킹, 비트, 수학, 복잡도), 네트워크 1(소켓), DB 2(동시성 제어, 인덱스), 시스템 디자인 1(로드 밸런싱), ML 기초 3(선형·로지스틱 회귀, 고전 모델, DL 아키텍처), ML 시스템 디자인 4(설계 절차, 모니터링, 피처·스큐, 후보 생성→랭킹), LLM 2(안전·가드레일, 파인튜닝).

---

## 3. 2단계 구현 계획

### 3.1 영역별 목표와 작업 방식

| 영역 | 목표 | 고쳐 쓸 기존 카드 | 새로 쓸 카드 | 방식 [판단] |
|---|---:|---:|---:|---|
| 코딩 | 51 | 약 15 (꼬리질문이 있는 정렬·최단 경로·Union-Find·DP 카드) | 약 36 | 패턴 카드 17종 × 3. 카드 하나 = 패턴 하나. 자작 문제 1~2개, 풀이 핵심, 복잡도, 실행 검증 코드, 외부 연습 문제 링크(제목+URL만)를 담는다. 레거시 "버블 정렬은?" 카드는 패턴 카드로 대체하고 그대로 둔다 |
| CS 기초 | 78 | 약 45 (OS·네트워크·DB 주제별 상위 카드. override `append` 로 꼬리질문·핵심 답·함정·근거 추가) | 약 33 (분산 21, DB 내부 6, 나머지 보충) | 분산 7주제는 전부 새로 쓴다. 근거는 MIT 6.5840·DDIA 장 링크를 쓴다 |
| 시스템 디자인 | 40 | 약 4 (로드 밸런싱 2, SQL vs NoSQL 2) | 약 36 | 빌딩 블록 개념 카드 24장(주제 8 × 3) + 사례 카드 12장 이상(open, 5단계 템플릿) |
| ML 기초 | 45 | 약 39 (근접 47장에서 고른다) | 약 6 (회귀 2, 고전 모델 2, DL 아키텍처 2) | 근접 카드에 세 필드를 더하는 일이 대부분이다. 새 필드만 바뀌므로 재검수 범위가 좁다 |
| ML 시스템 디자인 | 40 | 20 (전부 근접) | 약 20 | 사례 카드를 5단계 템플릿으로 재구성한다. 빈 사례(검색 자동완성·광고 입찰·이상 탐지 등)와 빌딩 블록 1~2장 주제를 보충한다 |
| LLM·에이전트 | 42 | 약 17 (io-llm·io-rag) | 약 25 (`llm-scale` 3, 파인튜닝 3, 안전 3, 추론 보충 등) | CS329Z 파생 카드는 계약상 "강의에서 말하지 않은 지식" 을 넣을 수 없다(CONTRACT §3 체크리스트). 그래서 함정·근거를 강의 구간 안에서만 쓸 수 있고, 집계에는 그 조건을 만족한 카드만 넣는다 |
| **합계** | **296** | **약 140** | **약 156** | |

### 3.2 스키마 변경 (계약 변경 PR)

원칙: **기존 카드는 깨지 않는다.** 새 필드는 `scopeRefs` 를 가진 카드에만 필수로 건다. 정처기 트랙의 `syllabusRefs` + manifest + `ingest eip-coverage` 패턴(§3.2 CONTRACT, #23)을 그대로 쓴다. 이미 검증된 기계라 새 발명이 없다.

| 변경 | 내용 | 이유 |
|---|---|---|
| 범위 manifest (신규, CC 소유) | `pipeline/manifests/interview/bigtech-2027.json`: 영역 6개 → 주제 89개(§2.3 의 id·이름), 주제별 출처 URL, 영역별 목표 수(40), 주제별 최소 수(3) | 범위 표를 데이터로 둔다. 커버리지 검사·모의면접 영역 선택·준비도가 같은 정본을 읽는다 |
| `question.scopeRefs` (신규) | manifest 주제 id 배열, 1개 이상. 시험 트랙 카드는 금지 | 정규식 분류를 없앤다. 한 카드가 두 주제에 걸치면 둘 다 적되, 커버리지는 첫 번째 주제로만 센다 |
| `question.coreAnswerKo` (신규) | 30초 핵심 답. 80~250자 | 수용 기준. 말하기 속도를 분당 약 350음절로 잡으면 30초는 약 175음절, 공백 포함 약 220자다 [판단] |
| `question.pitfalls[]` (신규) | 흔한 오답/함정. 1개 이상, 각 ≤300자 | 수용 기준. open 의 `deductions` 와 겹쳐도 된다. 학습용 서술이므로 따로 둔다 |
| `question.references[]` (신규) | `{title, url}` 1개 이상. 1차 출처 우선(공식 문서·논문·교재 장) | 수용 기준. 출처 배지(`sourceId`)는 카드의 법적 출처이고, `references` 는 주장의 근거다 |
| 깊은 답 | 모든 유형에서 본문 `## 해설`. open 도 `## 해설` 을 필수로 하고 **제출 뒤 보여 준다** | open 의 `modelAnswerKo` ≤1500자로는 시스템 디자인 답이 안 들어간다. 길이 제한은 건드리지 않고 깊은 답을 본문으로 옮긴다 |
| 채점 기준 | `scopeRefs` 카드는 유형과 상관없이 `rubric` 필수. concept 도 포함(스키마는 이미 허용) | 모의면접은 모든 카드에 채점 기준을 공개해야 한다 |
| 꼬리질문 | **바꾸지 않는다**. `scopeRefs` 카드에는 `followUps` 필수(정확히 3개) | "2개 이상" 은 3개로 충족된다. 2–3개로 풀면 API 3-튜플 타입·UI·패리티 테스트를 모두 고쳐야 해서 이득이 없다 |
| 설계 템플릿 | `scopeRefs` 가 `sd-*`·`mlsd-*` 사례 주제인 open 카드는 `## 해설` 안에 `### 요구사항` `### 추정` `### 설계` `### 병목` `### 트레이드오프` 5절을 필수로 한다(`ingest check`). rubric `criteria` 도 5절과 1:1 로 둔다 | Meta 공식 평가 축(Problem navigation·Solution design·Technical excellence)과 Amazon 의 "Clarify the purpose … ask questions" 와 맞는다 |
| 코딩 카드 | `coding: {pattern, problems: [{title, selfMade: bool, url?, keyIdea, time, space}]}`. `selfMade: false` 면 `url` 필수이고 본문에 지문을 쓰지 않는다. 코드는 `pipeline/tests/test_interview_code.py` 로 실행 검증한다(기존 방식) | 문제 원문을 복제하지 않는다. 외부 문제는 링크만 둔다(§4 결정 5) |
| 토픽 (`topics.yaml`) | `system-design`, `distributed-systems` 를 `cs-core` 아래에 추가. 가중치 예: `{mle: 2, agent: 2, rs: 1}` | SD·분산 카드를 `network`·`data-engineering-sql` 에 넣으면 대시보드 카드 수가 거짓이 된다 |
| CONTRACT §3.6 (신규) | 면접 트랙 카드 규칙: 위 필드, 템플릿, 검수 체크리스트에 "근거 URL 이 주장을 실제로 뒷받침하는가" 추가 | |

### 3.3 기능: 모의면접 모드와 준비도 지표

**저장 (서버 SQLite, CC)**: 새 테이블 2개. FSRS 테이블과 섞지 않는다.
- `mock_session(id, domain, started_at, finished_at, time_limit_sec)`
- `mock_answer(session_id, card_id, self_score 1..4, elapsed_sec, revealed_at, answered_at)`
- FSRS 평점과 따로 두는 이유가 있다. FSRS 평점은 "기억이 났는가" 를 재고, 모의면접 점수는 "면접 답으로 몇 점인가" 를 잰다. 둘을 한 열에 넣으면 복습 간격과 준비도가 서로 오염된다. 대신 제출할 때 같은 점수로 FSRS 평점도 한 번 기록하는 것을 추천한다(§4 결정 7).

**API (서버)**
- `POST /api/mock/sessions {domain, count, timeLimitSec}` → 출제 목록을 돌려준다.
- `POST /api/mock/sessions/{id}/answers {cardId, selfScore, elapsedSec}`
- `POST /api/mock/sessions/{id}/finish`
- `GET /api/mock/readiness`
- 채점 기준·모범답안은 답 공개 요청 뒤에만 준다. 기존 `revealRubric` 과 같은 규칙이다(CONTRACT §3).

**출제 규칙 (순수 함수, 서버)**
- 후보: 그 영역 manifest 주제의 `scopeRefs` 카드 중 숨김이 아니고 mcq 가 아닌 카드.
- 순서: 최근 점수 1 → 2 → 처음 보는 카드 → 3 → 4.
- 같은 단계 안에서는 마지막으로 푼 날이 오래된 것이 먼저이고, 그다음은 세션 시드 무작위다.
- 한 세션에서 같은 주제는 최대 2장까지만 낸다. 낮은 점수 카드만 연속으로 나오지 않게 한다.
- 시드를 저장하므로 같은 세션은 같은 순서로 재현된다.

**타이머**: 문항별 기본 시간은 concept 3분, open 8분, 설계 사례 35분이다(Meta 설계 면접 45분에서 질문 시간을 뺀 값 [판단]). 세션 전체 제한은 선택이다. 시간이 끝나면 답을 자동 공개하고 자가평가를 요구한다. 기록은 `elapsed_sec` 에 남긴다.

**화면 흐름 (web)**: 영역 선택 → 문항 표시와 타이머 → 답 작성(선택, 서버로 보내지 않는다. CONTRACT §5 와 같다) → 공개(핵심 답·깊은 답·채점 기준·함정·꼬리질문) → 자가평가 1~4 → 다음 문항.

**준비도 지표 (순수 함수, 서버 계산, web 표시)**
- 영역 점수 = 그 영역에서 한 번 이상 답한 카드들의 **최근 점수 평균**이다. 전체 이력 평균으로 하면 초반의 낮은 점수가 계속 끌어내린다.
- 영역별 최근 학습일 = `mock_answer.answered_at` 의 최댓값이다.
- 준비 완료 = 다음 둘을 모두 만족할 때다.
  1. 모든 영역의 점수가 3.0 이상이다. 영역마다 답한 카드가 **최소 10장**이어야 한다. 1장에 4점이면 준비 완료가 되는 문제를 막는다(§4 결정 6).
  2. 모든 영역에서 최근 14일 안에 끝낸(`finished_at`) 세션이 1회 이상 있다.
- 경계 규칙: 3.0 은 포함한다. 14일은 '지금 − 14×24시간' 이후다. "오늘" 판정은 복습 큐와 같은 시간대 규칙(API.md §4.3)을 쓴다.

### 3.4 테스트

| 대상 | 테스트 | 위치 |
|---|---|---|
| 스키마 | 새 필드의 형식, `scopeRefs` 카드에만 걸리는 필수 규칙, 템플릿 5절 검사, 코딩 카드의 `selfMade:false ⇒ url` 와 지문 금지, 시험 트랙에서 `scopeRefs` 금지, 기존 카드 무변경 회귀 | `pipeline/tests/test_interview_schema.py`, `test_schema.py` |
| 커버리지 | `ingest interview-coverage`: 주제별 수, 영역별 수, 미달 목록. 처음에는 보고만 하고, 마지막 콘텐츠 PR 에서 실패 조건(주제 <3 또는 영역 <40)으로 바꾼다 | `pipeline/study_pipeline/coverage.py`(가칭), CI `content.yml` |
| 출제 로직 | 점수 단계 순서, 처음 보는 카드의 위치, 주제당 2장 상한, 숨김·mcq 제외, 같은 시드면 같은 순서 | `server/src/mock/*.rs` 단위 테스트 |
| 준비도 | 2.99 와 3.00, 9장과 10장, 14일 경계(13일 23시간·14일 1시간), 영역 하나라도 세션이 없으면 미완, 최근 점수가 이전 점수를 대체하는지 | 같은 곳 |
| API·패리티 | 새 엔드포인트 오류 형식(API.md §1.1), 공개 전 채점 기준 미노출 | `server` 통합 테스트, `tests/parity/` (새 카드 필드) |
| E2E | 영역 선택 → 타이머(가짜 시계) → 공개 → 자가평가 → 준비도 갱신, 375px·1440px 가로 스크롤 없음(CONTRACT §5) | `tests/e2e/mock-interview.spec.ts` |

### 3.5 공용 컴포넌트 변경 여부

**결론: 공용 계약은 바꾼다. 공용 UI 컴포넌트(`components/ui/*`, `components/common/*`)는 바꾸지 않는다.**

| 파일 | 소유 (CONTRACT §1) | 변경 |
|---|---|---|
| `content/schema.json`, `docs/CONTRACT.md`, `content/topics.yaml` | 공용 | §3.2 의 필드·규칙, 주제 2개 |
| `server/src/content/{model,loader}.rs`, 새 `server/src/mock/` | CC | 새 필드 로드·노출, 모의면접 API |
| `lib/content/{types,load}.ts` | AG | 새 필드 전달(패리티) |
| `components/questions/concept-card-body.tsx`, `quiz-card-body.tsx` | AG | 공개 뒤 핵심 답·함정·근거 표시, open 의 `## 해설` 표시 |
| 새 `app/interview/mock/`, `components/interview/*`, `lib/interview/use-countdown.ts` | AG | 모의면접 화면·준비도 카드·타이머 훅 |
| `components/layout/app-header.tsx` | AG | "모의면접" 메뉴 1줄 |
| `components/eip/mock-exam.tsx` | (정처기 트랙) | **바꾸지 않는다.** 타이머 로직이 20줄 안팎이라 공통화보다 따로 두는 편이 싸다. Newton 트랙과 충돌도 없다 |

AG 소유 파일은 #24·#89 선례를 따른다. CC 가 작성하고 Codex 가 대행 검토한 뒤 AG 가 사후 확인한다(§4 결정 9).

### 3.6 PR 분할 계획

기능 PR (순서대로, 앞 PR 이 병합돼야 다음을 연다)

| # | PR | 내용 | 예상 크기 |
|---|---|---|---|
| F0 | `docs` 이 보고서 | 이 문서 | 문서 1 |
| F1 | `chore(contract)` 면접 트랙 계약 | §3.2 전부(schema·CONTRACT §3.6·topics 2개·manifest), `ingest check` 규칙, 스키마 테스트. 카드 변경 없음 | ±500줄 |
| F2 | `feat(pipeline)` 커버리지 검사 | `ingest interview-coverage` + CI 보고 모드 | ±250줄 |
| F3 | `feat(server)` 새 필드 노출 + 모의면접 API | 테이블·엔드포인트·출제·준비도, Rust 테스트, API.md | ±700줄 |
| F4 | `feat(ui)` 카드 화면 새 필드 | 카드 본문 2개, types·load, 패리티 | ±300줄 |
| F5 | `feat(ui)` 모의면접·준비도 화면 | 새 라우트·컴포넌트·훅·메뉴, E2E | ±700줄 |

콘텐츠 PR (F1 병합 뒤 시작. F3~F5 와 병렬. PR 하나에 카드 8~10장, 꼬리질문 24~30개 이하)

| 순서 | 영역 | PR 수 | 카드 | 이유 |
|---|---|---:|---:|---|
| 1 | 시스템 디자인 | 5 | 40 (신규 36) | 0장 주제가 가장 많고, 모든 회사 공식 가이드에 있다 |
| 2 | CS: 분산 | 3 | 21 (신규) | 0장. 시스템 디자인 꼬리질문과 바로 이어진다 |
| 3 | ML 시스템 디자인 | 4 | 40 (보강 20 + 신규 20) | 목표 직무의 핵심 라운드. 근접 카드가 많아 빨리 끝난다 |
| 4 | LLM·에이전트 | 5 | 42 (보강 17 + 신규 25) | `llm-scale` 은 Research Engineer 에 필수다 |
| 5 | ML 기초 | 5 | 45 (보강 39 + 신규 6) | 대부분 필드 추가라 검수가 가볍다 |
| 6 | 코딩 | 6 | 51 (보강 15 + 신규 36) | 실행 테스트가 붙어 PR 당 시간이 가장 많이 든다 |
| 7 | CS: OS·네트워크·DB | 6 | 57 (보강 45 + 신규 12) | 레거시 카드 보강. 마지막에 커버리지를 실패 조건으로 바꾼다 |
| | **합계** | **34** | **296** | |

### 3.7 검수 비용

- 실측: #86 에서 Gemini `ai review` 5회로 13장을 검수했고 약 14점이 들었다. 그 주 사용량은 주간 182.7/500 이었다.
- 296장을 같은 비율로 계산하면 약 320점이다. 재검수를 더하면 약 400점이다. Gemini 하나로는 주간 한도 안에서 2주 이상 걸린다.
- Codex(`gpt-6.2-sol`, `codex exec` 직접 호출)를 병행하면 기간을 절반으로 줄일 수 있다. 어느 쪽이든 생성 계열(Claude)과 다르므로 계약상 문제가 없다.
- 오너 결정이 필요하다(§4 결정 8).

---

## 4. 오너 결정 (확정 2026-12-31)

**주인 결정 2026-12-31 (item 102): 아래 11개 모두 '추천' 열대로 확정.** 이 트랙의 PR 은 준비되는 대로 push·PR 을 연다(병합은 주인만).

| # | 결정 | 추천 | 이유 |
|---|---|---|---|
| 1 | 모의면접을 범위로 되돌릴지 (2026-11-16 범위 제외 결정의 번복) | **되돌린다** | 이번 목표(면접 통과)의 수용 기준이 모의면접과 준비도를 요구한다. CONTRACT §4·PLAN 비범위 문구는 F1 에서 고친다 |
| 2 | Research Engineer 직무 | **새 roleId 를 만들지 않는다.** `mle`+`rs` 태그를 함께 쓴다 | 새 roleId 는 서버 `RoleId`·웹 `ROLE_IDS`·topics 가중치를 모두 고쳐야 한다. RE 에 필요한 깊이는 `llm-scale`·ML 코딩 주제로 채운다 |
| 3 | 토픽 `system-design`, `distributed-systems` 추가 | 추가 | §3.2. 없으면 대시보드 카드 수가 틀린다 |
| 4 | "영역별 40장" 의 CS 기초 해석 | CS 기초 전체 40장 + 주제당 3장(결과적으로 78장) | 하위 4개마다 40장이면 160장이 되고, 면접 빈도에 비해 과하다 |
| 5 | 코딩 카드의 외부 문제 링크(LeetCode 등 제목+URL) | 허용. 지문·해설 복제는 금지 | 링크는 사실 정보이고, 연습량은 외부 판에서 확보하는 것이 현실적이다(MLE_RESEARCH §2.2 의 판단과 같다) |
| 6 | 준비도 평균의 정의 | 카드별 최근 점수 평균, 영역당 최소 10장 | §3.3. 이 하한이 없으면 1장으로 준비 완료가 된다 |
| 7 | 모의면접 자가평가를 FSRS 평점으로도 기록할지 | 기록한다(1→Again … 4→Easy) | 같은 카드를 복습 큐와 모의면접에서 이중으로 관리하지 않는다 |
| 8 | 교차 검수 예산 | Gemini + Codex 병행 허용 | §3.7. 한쪽만 쓰면 2주 이상 걸린다 |
| 9 | AG 소유 화면 파일 | #24·#89 선례(CC 작성 → Codex 대행 검토 → AG 사후 확인) | AG 일정에 묶이지 않는다. AG 사후 확인은 아직 밀린 항목이 있다(STATUS 미완 1건) |
| 10 | 레거시 카드 처리 (Python 80장, 보강하지 않는 레거시 CS·코딩 카드) | 숨기지 않고 둔다. 모의면접 풀과 커버리지 집계에서만 뺀다(`scopeRefs` 가 없으면 자동으로 빠진다) | 복습 기록이 있는 카드를 숨기면 기록이 고아가 된다. 지우지 않는다 |
| 11 | CS329Z 파생 카드의 보강 | 강의 범위 안에서만 함정·근거를 단다. 근거는 구간 링크다. 그 외 LLM 주제는 interview-original 로 새로 쓴다 | CONTRACT §3 체크리스트("강의 밖 일반 지식 금지")를 지킨다 |

---

## 부록: 재현

- 집계 스크립트는 저장소 밖(`/tmp`)에서 돌렸다. 입력은 `content/questions/*/*.md` 의 frontmatter 와 `## 문제` 구간이고, `eip-*` 토픽은 뺐다.
- 분류 규칙은 §2.2 와 같다. 2단계 F2 의 `ingest interview-coverage` 가 이 스크립트를 대체한다. 그 뒤로는 정규식이 아니라 `scopeRefs` 로 센다.
