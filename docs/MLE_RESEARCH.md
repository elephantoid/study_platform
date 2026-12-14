# ML Engineer 면접 질문 강화: 1단계 조사

작성: 2026-12-07 (CC). 이 조사 단계에서는 콘텐츠를 고치지 않았다. 기준 커밋: `origin/main` `7cc9327`.
목표(주인 지시 2026-12-07): 빅테크 수준 ML engineer(`roleId: mle`) 직무면접 대비. 범위는 기초부터 심화까지다. 면접 질문에는 늘 꼬리질문이 붙으므로 함께 공부하게 한다. 개념 카드와 퀴즈 카드는 나눈다. 질문은 "~를 설명하세요 / 왜 ~ / 트레이드오프는?" 같은 면접 질문 형태로 쓰고, 키워드 한 단어로 묻지 않는다.

표기 규칙
- **[집계]**: 이 커밋의 `content/questions/` 를 스크립트로 센 값이다.
- **[확인]**: 공개 페이지를 2026-12-07 에 직접 열어서 확인했다.
- **[후기]**: 익명 응시 후기다. 회사 공식 자료가 아니고, 서로 어긋나는 내용도 있다.
- **[판단]**: 내 판단이다. 근거를 같이 적었다.

---

## 0. 결론 요약

1. **mle 카드는 318장(노출 301장)이지만 빅테크 MLE 면접의 핵심 라운드 두 개에 해당하는 카드가 0장이다** [집계]. ML 시스템 디자인(`ml-systems` 토픽)이 0장이고, RAG·검색(`rag-retrieval`)이 0장이다. LLM 학습·평가는 3장, 트랜스포머는 5장뿐이다.
2. **기존 카드는 '한국어 기술면접 레포 추출본'이 대부분이다.** boost-devs 238장, gyoogle 30, jbee 16, jobhope 15장이다. 개념 카드(`concept`)가 299장, 퀴즈 카드(`open`)는 19장이다. 꼬리질문은 27장(9%)에만 있고 그중 20장이 알고리즘이다. **ML·DL 카드 80장 가운데 꼬리질문이 달린 카드는 0장이다.** 전부 `draft` 이고 `review` 기록이 있는 카드도 0장이다 [집계].
3. **질문 형태**: 노출 카드 301장 중 '정의·설명형'이 192장(64%)이다. '왜'는 43장, '어떻게·설계'는 40장, '비교·트레이드오프'는 18장(6%)이다. 키워드·제목형으로 남은 카드가 8장 있다(예: `boost-algo-019` "Minimum Spanning Tree"). 빅테크 면접은 시나리오와 트레이드오프 질문이 중심인데, 이 비율은 반대로 쏠려 있다 [집계, 분류는 정규식 근사].
4. **우선순위 1 은 ML 시스템 디자인, 2 는 LLM/GenAI 응용(파인튜닝·RAG·평가·서빙)이다.** 둘 다 면접 빈도 3 에 부족도 3 이다 (§3). Meta 는 2026년부터 ML 디자인 라운드를 하위 분야별로 나눴고, 그 대부분이 GenAI/LLM 이라는 2차 보고가 있다 [후기·2차].
5. **새 카드를 쓰려면 계약 변경이 필요했다.** 자체 작성 면접 카드에 맞는 `sourceId` 가 `sources.yaml` 에 없다. `eip-original` 은 시험 트랙 전용이다(attribution 이 정보처리기사 출제기준을 가리킨다). 새 소스 하나(예: `mle-original`)를 계약 변경 PR 로 추가해야 한다. 주인 결정(2026-12-07): 선택지 A, 이름은 직무 공통 `interview-original` (§5, #42).

---

## 1. 현황 [집계]

집계 스크립트는 `roles` 에 `mle` 가 든 모든 `content/questions/**/*.md` 를 읽었다. `hidden` 카드(17장)는 화면에 안 나오므로 아래 표 대부분은 노출 카드 301장 기준이다.

### 1.1 토픽별

| 토픽 | 노출 | concept | open | 꼬리질문 | 출처 |
|---|---:|---:|---:|---:|---|
| python | 80 | 80 | 0 | 0 | boost 71, jbee 8, gyoogle 1 |
| deep-learning | 49 | 46 | 3 | 0 | boost 46, CME295 3 |
| algorithm | 36 | 36 | 0 | 20 | boost 23, gyoogle 8, jobhope 5, jbee 2 (hidden 포함 38) |
| statistics-math | 35 | 35 | 0 | 4 | boost 35 |
| operating-system | 34 | 34 | 0 | 0 | gyoogle 13, boost 15, jobhope 4, jbee 2 |
| machine-learning | 31 | 30 | 1 | 0 | boost 29, CME295 1, jbee 1 |
| data-structure | 19 | 19 | 0 | 3 | (hidden 포함 34) |
| ai-agents | 7 | 0 | 7 | 0 | CS329Z |
| transformers-llm | 5 | 0 | 5 | 0 | CME295 |
| llm-training-eval | 3 | 0 | 3 | 0 | CME295 2, CS329Z 1 |
| linear-algebra | 2 | 2 | 0 | 0 | jobhope |
| **ml-systems** | **0** | | | | topics.yaml 의 mle 가중치는 3 |
| **rag-retrieval** | **0** | | | | mle 가중치 2 |
| data-engineering-sql | 0 (mle 태그 없음) | | | | mle 가중치 1 |

- 상태: 318장 모두 `draft`, `generation.by: claude-code` 다. `review` 가 있는 카드는 없다. 알고리즘 꼬리질문 33개는 Gemini 로 두 번 검수했지만 `review` 필드는 쓰지 않았다(`docs/STATUS.md`).
- 난이도: intermediate 306, basic 6, advanced 6. 추출기가 기본값을 넣었을 뿐이라 난이도 신호로 쓸 수 없다.

### 1.2 내용 진단 (ML·DL·통계)

- **boost-devs ML/DL 카드는 2019년 무렵 한국 면접 질문 모음을 그대로 옮긴 것이다.** 시대에 뒤처졌거나 면접 가치가 낮은 문항이 섞여 있다. 예: `boost-dl-037` "어느 정도 돌아가는 녀석을 작성하기까지 몇시간 정도 걸릴까?", `boost-dl-009` 볼츠만 머신, `boost-dl-003` TF vs PyTorch. 반대로 편향-분산 분해, 클래스 불균형, 데이터 누수, 캘리브레이션, 분포 이동, Adam/AdamW 와 학습률 스케줄, 혼합 정밀도, LayerNorm/RMSNorm, KV 캐시 같은 현재 면접 단골 주제는 없다.
- 기존 카드의 모범답안은 원문 해설이다. 이 해설은 짧고 꼬리질문이 없다. 그래서 '설명 → 왜 → 트레이드오프' 로 이어지는 면접 흐름을 연습할 수 없다.
- 퀴즈 카드(`open`, rubric 있음)는 19장이고 전부 강의 기반이다(CME295 L1, CS329Z L1). ML 기초 퀴즈는 `cme295-2025au-l01-q01`(불균형 지표) 1장뿐이다.

---

## 2. 빅테크 MLE 면접 범위와 대조한 공백표

### 2.1 근거 (2026-12-07 열람)

| 출처 | 확인한 범위 | 등급 |
|---|---|---|
| Chip Huyen, *Machine Learning Interviews* — https://huyenchip.com/ml-interviews-book/ | Part II 지식 질문(200+): 수학(선형대수·미적분/볼록 최적화·확률·통계), CS(알고리즘·복잡도·자료구조), ML 워크플로(기초·샘플링과 학습 데이터·목적함수·지표와 평가), ML 알고리즘(고전 ML·딥러닝·신경망 학습). Part I 에 행동 면접과 면접 과정 | [확인] |
| Chip Huyen, *ML Systems Design* — https://huyenchip.com/machine-learning-systems-design/toc.html | 연구 vs 프로덕션, 성능·연산 요구, 설계 단계(프로젝트 설정 → 데이터 파이프라인 → 모델링 → 서빙), 사례(검색 랭킹, 사기 탐지, ML 플랫폼 등) | [확인] |
| Aminian & Xu, *ML System Design Interview* 목차 — https://bytebytego.com/courses/machine-learning-system-design-interview | 사례 10개: 시각 검색, 이미지 블러링, 동영상 검색, 유해 콘텐츠 탐지, 동영상 추천, 이벤트 추천, 광고 클릭 예측, 유사 숙소, 뉴스피드, 알 수도 있는 사람 | [확인] (목차만) |
| Prepfully Meta MLE 가이드 — https://prepfully.com/interview-guides/meta-machine-learning-engineer.md | 코딩 2회(1회는 2025-10부터 AI 보조 코딩으로 대체), ML 시스템 디자인(E4·E5 1회, E6 2회), 행동 1회. 2026년 ML 디자인 라운드가 하위 분야별로 바뀜(대부분 GenAI/LLM, 일부 CV) | [2차] (내부 문서 인용 주장은 확인 못 함) |
| Glassdoor Meta·Google MLE 후기 (예: https://www.glassdoor.com/Interview/Google-Interview-E9079-RVW80428699.htm) | Google ML 도메인 라운드: 손실함수와 모델 트레이드오프를 깊게 묻는다. 멀티헤드 어텐션 클래스 구현, 다항 분포 샘플링 구현 같은 ML 코딩. Meta ML 디자인은 피드 랭킹·추천·마켓플레이스 분류·안전장치가 있는 대화형 비서 | [후기] |

문항 원문은 어디에서도 옮기지 않는다. 위 자료는 **주제 범위** 판단에만 썼고, 카드 문장은 모두 새로 쓴다.

### 2.2 공백표

빈도: 빅테크 MLE 루프에서 그 영역이 나오는 정도. 3 = 거의 모든 루프에 전용 라운드가 있거나 매번 나온다, 2 = 자주 나온다, 1 = 직무·회사에 따라 나온다 [판단, §2.1 근거].
부족도: 3 = 카드 0~5장, 2 = 카드는 있으나 낡았거나 꼬리질문·퀴즈가 없다, 1 = 대체로 충분하다.

| 영역 | 세부 | 현재 카드 | 빈도 | 부족도 | 점수 |
|---|---|---|---:|---:|---:|
| **ML 시스템 디자인** | 문제 정의·지표 연결, 데이터·라벨, 피처·피처 스토어, 후보 생성 → 랭킹 다단계, 오프라인/온라인 평가, 학습-서빙 스큐, 서빙 지연, 모니터링·드리프트. 시나리오(추천·검색·광고 CTR·사기 탐지·유해 콘텐츠) | 0 | 3 | 3 | **9** |
| **LLM/GenAI 응용** | 파인튜닝(SFT·LoRA·선호 최적화), RAG(청킹·검색·재순위·평가), LLM 평가(LLM-as-judge·오염), 서빙(KV 캐시·배칭·양자화·추측 디코딩), 안전장치 | 8 (transformers-llm 5 + llm-training-eval 3), RAG 0 | 3 | 3 | **9** |
| ML 코딩 | numpy 로 로지스틱 회귀·k-means·소프트맥스·어텐션 구현, 샘플링 구현, 수치 안정성 | 0 (boost-dl-036~040 은 "몇 줄일까" 식 잡담) | 2 | 3 | 6 |
| MLOps | 배포 전략(섀도·카나리), A/B 테스트 설계·함정, 재현성, 데이터 품질 검사, 재학습 주기 | 0 (`boost-stat-018/021` 검정력·표본 크기만) | 2 | 3 | 6 |
| 딥러닝 심화 | 옵티마이저(AdamW·워밍업·스케줄), 정규화층, 학습 안정성(발산·NaN·손실 급등), 혼합 정밀도, 분산 학습(DDP·FSDP) | 49 (낡은 boost 위주, 꼬리질문 0) | 3 | 2 | 6 |
| ML 기초 | 편향-분산, 정규화, 평가지표·캘리브레이션, 불균형, 누수, 교차검증 | 31 (꼬리질문 0, 퀴즈 1) | 3 | 2 | 6 |
| 확률·통계 | 분포, 추정, 검정, 베이지안 | 35 (분포 카드 4장에 꼬리질문) | 2 | 1 | 2 |
| 일반 코딩(DSA) | 자료구조·알고리즘 | 55 (꼬리질문 23장) | 3 | 1 | 3 |
| SQL·pandas | 집계·윈도 함수, 데이터 조작 | 0 (mle 태그 기준) | 1 | 3 | 3 |
| 행동 면접 | 갈등, 모호함, 영향력, 실패 | 0 | 3 | 3 | 9* |

\* 행동 면접은 점수는 높지만 **카드로 만들 이점이 적다** [판단]. 답의 내용이 지원자 본인의 경험이라 모범답안을 정할 수 없다. 이 플랫폼에서 할 수 있는 일은 질문 유형과 STAR 구조 점검표 정도다. 그래서 우선순위에서 뺐다. 일반 코딩도 같은 이유로 빼고 LeetCode 같은 외부 연습에 맡긴다.

---

## 3. 우선순위와 단계별 작성 계획

| 순위 | 영역 | 토픽(`topicId`) | 근거 |
|---|---|---|---|
| 1 | ML 시스템 디자인 | `ml-systems` | 모든 루프에 전용 라운드가 있다. 카드 0장 |
| 2 | LLM/GenAI 응용 | `llm-training-eval`, `rag-retrieval`, `transformers-llm` | 2026 Meta 디자인 라운드의 주류[2차]. 카드가 거의 없다 |
| 3 | ML 코딩 | `machine-learning`·`deep-learning` (코드는 실행 검증) | Google 후기에 반복해서 나온다 |
| 4 | MLOps·실험 | `ml-systems` | 시스템 디자인 꼬리질문으로 바로 이어진다 |
| 5 | 딥러닝·ML 기초 보강 | `deep-learning`, `machine-learning` | 카드는 있다. 꼬리질문 추가와 낡은 문항 정리가 필요하다 |

새 토픽은 만들지 않는다. 기존 `ml-systems`·`rag-retrieval` 등이 위 영역을 모두 받는다. 그래서 `topics.yaml` 계약은 바꾸지 않는다.

### 3.1 카드 설계 원칙

- **묶음 하나 = 개념 카드 + 면접(퀴즈) 카드.** 개념 카드(`concept`)는 "~를 설명하세요" 형태의 문제와 `## 해설` 을 가진다. 면접 카드(`open`)는 시나리오나 트레이드오프 질문과 `rubric`(mustHave·criteria·modelAnswerKo)을 가진다. 면접 카드의 `reviewTarget.cardId` 는 같은 묶음의 개념 카드를 가리킨다(오답 시 이동).
- **꼬리질문은 정확히 3개**(CONTRACT §3, 스키마 `minItems: 3`). 작업 지시는 "2~3개"였지만 계약이 3개로 고정이다. 꼬리질문은 면접관이 실제로 파고드는 방향으로 쓴다: ① 왜 그 선택인가 ② 실패 모드·엣지 케이스 ③ 규모나 제약이 바뀌면 어떻게 되는가.
- **질문 형태**: 키워드 한 단어로 묻지 않는다. '설명하세요 / 왜 / 트레이드오프 / 이 상황이면 어떻게' 중 하나로 쓴다.
- 수식은 KaTeX 호환 LaTeX(`\operatorname{Var}`, `\mathbb{E}`)로 쓰고 `tests/test_card_math.py` 의 검사를 따른다. 코드는 `pipeline/tests/` 에 실행 테스트를 두고 해시를 고정한다(`test_card_code.py` 방식).
- 생성: `generation.by: claude-code`, `status: draft`. 검수는 CONTRACT §3 대로 다른 계열(AG/Gemini 또는 Codex)이 한다.

### 3.2 PR 단위

| PR | 내용 | 분량 | 상태 |
|---|---|---|---|
| 0 | 이 문서 | 문서 1 | #41 |
| 1 (계약) | `sources.yaml` 에 `interview-original` 추가 + CONTRACT §3.3 (§5 결정 A, 직무 공통 이름) | 소스 1 | #42 |
| 2 | ML 시스템 디자인 ① 프레임워크: 설계 절차, 오프라인↔온라인 지표, 학습-서빙 스큐와 피처 스토어, 모니터링·드리프트 | concept 4 + open 4, 꼬리질문 24 | #43 |
| 3 | ML 시스템 디자인 ② 시나리오: 광고 CTR 예측, 상품 검색 랭킹, 유해 콘텐츠, 친구 추천 (피드·사기 탐지는 PR 2 의 q01·q04 가 이미 다룸) | concept 3(다단계·투 타워, 음성 다운샘플링 보정, 라벨링 전략) + open 4, 꼬리질문 21 | #45 |
| 4 | LLM ① RAG·평가·적응 방식: RAG 파이프라인과 실패 모드, 검색/생성 분리 평가, 프롬프트 vs RAG vs LoRA, LLM 평가와 오염 (RAG 가 0장이라 원래 PR 5 의 RAG 를 앞당김) | concept 4 + open 4, 꼬리질문 24 | #44 |
| 5 | LLM ② 서빙·정렬: KV 캐시·배칭·양자화·추측 디코딩, 선호 최적화(RLHF·DPO), 안전장치 | concept 4 + open 3, 꼬리질문 21 | #46 (#44 위) |
| 6 | ML 코딩: 안정 softmax·교차 엔트로피, 로지스틱 회귀, k-means++, 인과 멀티헤드 어텐션, 범주 샘플링·top-p. open 의 `## 해설` 은 화면에 안 나와 코드를 보일 수 없으므로 concept 로 씀. numpy 는 pipeline dev 의존성 | concept 5, 꼬리질문 15, 실행 테스트 10 | #47 |
| 7 | MLOps·실험: A/B 설계(표본 크기·CUPED)와 함정, 배포 전략, 자동 재학습 파이프라인, 재현성 | concept 2 + open 3, 꼬리질문 15 | #48 |
| 8 | 기존 ML·DL 카드: 핵심 8장에 꼬리질문(`pipeline/overrides/interview.yaml`), 틀린 해설 3장은 append 로 바로잡음. 숨김 9장·재작성 5장은 §6(주인 결정 후 반영) | 8장, 꼬리질문 24 · 숨김 9 · 재작성 5 | #49 · (이 PR) |

PR 하나에 카드 8~10장, 꼬리질문 24~30개를 넘기지 않는다. 그래야 검수자 한 번에 다 볼 수 있다.

---

## 4. 검수 계획과 한계

- CONTRACT §3 은 CC 문항을 AG(Gemini)가 검수하게 한다. 2026-12-07 기준 Gemini 벤더 한도는 12-08 이후 복구된다. Codex 는 주간 245/300 이다. 그래서 이번 초안은 Codex `luna` 로 **후보 지적만** 받고, 모든 지적은 직접 확인한 뒤 반영한다. 정식 `review` 필드는 Gemini 복구 뒤 채운다.
- 같은 계열(Claude) 보조 검토는 '보조'로만 PR 에 적는다. `review` 필드에는 쓰지 않는다.
- **Gemini 검수 1차 (2026-12-10, `gemini-4-carbon` high, ai-harness `review` role, 폴백 차단)**: #43·#44·#45 의 19장을 봤다. 지적 19건을 모두 직접 확인해 반영했고 기각은 없다(io-mlsd-c02 의 P0 1건은 오류라기보다 IDCG 정의의 모호함이라 P1 로 보고 고쳤다). pass 18장에 `review` 를 기록했다. io-mlsd-c02 는 Gemini 판정이 fail 이라 §3 대로 고친 뒤 `review` 없이 재검수를 기다린다.
  - 막힌 것: 8장 묶음은 agy 10분 print timeout 에 걸렸고, 이어서 agy-gemini 벤더 한도(429 "Individual quota reached")로 닫혔다. 하네스는 Sonnet 으로 폴백하려 했지만 다른 계열로 대체하지 않으려고 중단했다.
  - 1차에서 남긴 것(LLM 11장, ML 코딩 5장, MLOps 5장, boost 13장, io-mlsd-c02 재검수)은 2차로 넘겼다.
- **Gemini 검수 2차 (2026-12-10, 같은 설정)**: #44·#46·#47·#48 의 21장을 봤다. 지적 24건 중 23건을 직접 확인해 반영했고 1건을 기각했다. 기각한 것은 io-llm-c03 해설의 "앞 토큰 K·V 를 다시 계산하면 길이 제곱"이다. K·V 재계산량에 대한 서술로는 맞는 문장이다. pass 19장에 `review` 를 기록했다. Gemini 가 fail 로 본 io-llm-q03(청크 프리필이 TTFT p99 의 해법이라고 씀)과 io-mlc-c04(머리 1개로 reshape·transpose 실수를 잡는다고 씀)는 고친 뒤 `review` 없이 재검수를 기다린다. 코드가 바뀐 io-mlc-c03(k-means 수렴 판정)·io-mlc-c05(주석)는 핀을 갱신했고, c03 에는 평행이동 테스트를 더했다.
  - boost 카드의 검수 기록 자리: `pipeline/overrides/*.yaml` 에 `review` 키를 더했다(`hidden` 과 같은 방식으로 frontmatter 에 복사되고, `test_hidden.py` 가 추출 카드의 review 와 override 가 같은지 본다).
  - 다시 막힌 것: a10·a12 를 받은 직후 agy-gemini 벤더 한도(429, 약 4h35m 뒤 리셋)에 걸려 boost 4묶음과 c02 재검수 호출은 폴백 차단으로 중단했다.
- **재검수 (2026-12-10 10:3x, 같은 설정, 1회 호출)**: io-mlsd-c02·io-llm-q03·io-mlc-c04 의 이전 fail 사유가 모두 해결된 것을 확인받았고 3장 모두 pass 다. c04 에서 모범답안만 고치고 남겨 둔 루브릭 키워드(단일 머리 복잡도) 1건을 반영했다. 3장에 `review` 를 기록했다.
  - 1차 후 남긴 것은 3차로 넘겼다.
- **Gemini 검수 3차 (2026-12-14, 같은 설정, 4회 호출)**: io-mle-q02·q03 과 boost 13장(#49 꼬리질문 8장, #50 재작성 5장)을 봤다. dl-041·045·046 은 #65·#75 에서 꼬리질문이 붙어 그 내용으로 봤다.
  - io-mle-q02·q03: 지적 없이 pass 라 `review` 를 기록했다.
  - boost: 지적 19건을 모두 직접 확인해 반영했다. 대부분 보강이 바로잡지 않은 원문 오류다(FPR·TPR 정의, '정규화=일반화'·'피처값이 줄어든다', 배깅이 편향도 줄인다, 추론 때 제거 확률 p 를 곱한다). 원문 문장 자체가 틀린 dl-029 는 `replace` 로, 나머지는 `append` 로 고쳤다. 우리가 쓴 꼬리질문 오류도 있었다. dl-028 은 "한 토큰씩 생성하면 BN 배치 통계를 쓸 수 없다"고 썼는데, BN 은 추론 때 이동 평균을 쓴다. dl-046 은 SGD+모멘텀의 파라미터당 바이트를 12 가 아니라 16 으로 적었다.
  - pass 5장(dl-003·019·032·041, ml-022)에 `review` 를 기록했다. 기록 위치는 override 의 `review` 키이고 재추출로 카드에 복사된다. Gemini 가 fail 로 본 7장(dl-028·029·030·046, ml-018·021·024)은 고친 뒤 재검수를 기다린다.
  - **같은 계열 문제**: #71·#73·#75 의 꼬리질문 24장은 override `author` 가 `gemini-4-neon` 이다(dl-045·046 포함). 이 카드를 Gemini 가 검수하면 자기 검수가 된다. `generation.by` 가 `claude-code`(추출기)라 스키마도 이를 막지 못한다. 그래서 dl-045 는 pass 였지만 `review` 를 적지 않았다. dl-046 의 지적은 사실이라 반영만 했다.
  - 출처 정정: override `author` 에 선택 키 `by` 를 두어 22장의 `generation.by` 를 `antigravity` 로 고쳤다(코디네이터 결정 2026-12-14, 스키마는 그대로). 이제 `reviewGate` 가 이 카드의 Gemini 검수를 막는다. 혼합 작성 2장(dl-045·046, `claude-opus-5-5 + gemini-4-neon`)은 `generation.by` 가 하나만 들어가므로 `claude-code` 로 두었다. 그래서 이 두 장의 Gemini 자기 검수는 스키마가 막지 못한다.
  - **codex 검수 (2026-12-14, `gpt-6.2-sol` medium, `codex exec` 직접 실행이라 폴백 없음, `ai stat` 원장에는 안 잡힘)**: Gemini 가 쓴 22장과 dl-045·046 을 6묶음으로 봤다. 지적 129건 중 126건을 직접 확인해 반영했고 3건을 기각했다. 기각한 것은 다음과 같다.
    - dl-007: 모범답안이 이미 "상위 5%라면" 이라는 가정을 밝혔다.
    - dl-035: "정확히 2배"는 모멘트 버퍼 기준으로 맞다.
    - ml-004: 10% 포함은 균등분포 확률 설명으로 충분하다.
  - 반영 내용: 꼬리질문의 조건 누락과 과도한 단정이 대부분이었다. 확실한 오류도 있었다. dl-026 루브릭이 "증강 전 분할"을 누수 원인으로 적었다. dl-034 는 `no_sync` 에 순전파를 빠뜨렸다. dl-046 은 FlashAttention 역전파에서 Q·K·V 를 빠뜨렸다. ml-014 는 `Hv` 비용을 `O(d)` 로, AdamW 를 헤시안 대각 근사로 적었다. ml-019 는 서버당 63.2% 라고 적었다. ml-020 은 구면 K-means 조건을 빠뜨렸다. ml-028 은 '볼록=유한 최적해'라고 적었다. ml-029 는 LSQR 메모리를 `O(p)` 로 적었다. 원문 오류는 9장에 `append` 로 바로잡았다(dl-007·008·015·021·026, ml-010·011·014·028·029 중 해당 카드).
  - `review.by: codex` 기록(스키마 허용): codex 가 pass 로 본 5장(dl-025·044, ml-004·006·026). codex 가 fail 로 본 19장은 고친 뒤 재검수를 기다린다.
  - 남은 것:
    - #65 꼬리질문 7장(dl-002·006·017·020, ml-001·023·027)의 Gemini 검수.
    - Gemini 재검수 6장(dl-028·029·030, ml-018·021·024).
    - codex 재검수 19장(dl-005·007·008·015·021·026·034·035·045·046, ml-002·005·010·011·014·019·020·028·029). 재검수 범위와 사람 확인 여부는 주인 결정이 필요하다.

## 5. 주인 결정이 필요한 것

**자체 작성 면접 카드의 출처(`sourceId`)**. 현재 `sources.yaml` 에 맞는 소스가 없다. `kind: original` 이면 스키마가 attribution 에 "실제 기출 아님" 문자열을 요구한다.

| 선택지 | 내용 | 평가 |
|---|---|---|
| **A (추천)** | 새 소스 `mle-original` (`kind: original`, `reuse: verbatim`, `license: CC-BY-4.0`, attribution 예: "study_platform 자체 제작 (CC BY 4.0) · 공개 ML 면접 가이드의 주제 범위만 참고 · 실제 기출 아님", url 은 이 문서의 GitHub 경로). 직무 공통으로 `interview-original` 로 이름 붙이는 변형도 가능 | 계약 변경은 한 줄이다. 기존 스키마 규칙을 그대로 쓴다. 출처 배지에 '자체 제작' 이 정직하게 나온다 |
| B | `eip-original` 재사용 | 변경은 없다. 하지만 attribution 이 정보처리기사 출제기준을 가리키므로 배지가 틀린 정보를 보인다 |
| C | 스키마를 바꿔 `kind: original` 에서 "실제 기출 아님" 요구를 없애고 새 소스 추가 | 면접 카드에 '기출' 이라는 말이 어색한 문제는 없어진다. 하지만 eip 안전장치를 약하게 만들 수 있고 계약 변경 범위가 커진다 |
| D | 강의·레포 소스에만 기대고 자체 작성은 하지 않음 | 계약은 그대로다. 하지만 시스템 디자인·LLM 응용 공백을 메울 소스가 없다(§2) |

## 6. 기존 ML·DL 카드 정리 제안

**주인 결정 2026-12-07**: §6.2 의 9장은 모두 숨기고, §6.3 의 5장은 재작성한다. `pipeline/overrides/interview.yaml` 에 반영했다(숨김은 `hidden`, 재작성은 틀린 문장 `replace` + 새 내용 `append`, boost-dl-041 은 문맥 없는 제목이라 `prompt` 도). 파일은 지우지 않았다.

`hidden` 은 스키마가 `decidedBy: human` 을 강제하므로 CC 는 넣지 않는다. 아래는 제안이고, 결정되면 `pipeline/overrides/interview.yaml` 에 `hidden` 이나 `replace`/`append` 로 넣고 `ingest extract` 한다. 파일은 지우지 않는다.

### 6.1 이번에 손본 카드 (PR 8)

| 카드 | 한 일 |
|---|---|
| boost-ml-018 ROC | append(임계값·AUC 의 확률 해석) + 꼬리 3: 불균형에서 ROC vs PR, 같은 AUC 다른 모델, 다중 클래스 평균 |
| boost-ml-021 L1·L2 | append(원문의 "작은 피처 값(아웃라이어)이 0" 오류 정정, 부분 기울기·사전분포 해석) + 꼬리 3: 상관 피처와 엘라스틱넷, λ 선택, 조기 종료와 암묵적 정규화 |
| boost-ml-022 교차검증 | 꼬리 3: 전처리 누수와 중첩 CV, 시계열·그룹 분할, k 선택과 딥러닝 |
| boost-ml-024 앙상블 | 꼬리 3: 배깅=분산·부스팅=편향, 정형 데이터에서 GBDT vs 신경망, 스태킹 OOF |
| boost-dl-019 손실 증가 | append(원문의 "local minima 탈출" 설명 보강: 미니배치 잡음·큰 학습률·모멘텀) + 꼬리 3: loss spike, 검증 손실과 정확도의 엇갈림, 학습 코드 점검 순서 |
| boost-dl-028 배치 정규화 | append(train/eval 통계, "Dropout·weight decay 불필요" 과장 정정, ICS 논쟁) + 꼬리 3: 작은 배치, 트랜스포머의 LN·Pre-LN, 미세조정 시 BN |
| boost-dl-029 드롭아웃 | 꼬리 3: inverted dropout, BN 과의 분산 이동, MC dropout |
| boost-dl-032 SGD·RMSprop·Adam | 꼬리 3: AdamW, 워밍업과 스케줄, 옵티마이저 상태 메모리와 ZeRO |

### 6.2 숨김 제안

| 카드 | 문제 | 사유 |
|---|---|---|
| boost-dl-036 | MNIST MLP 를 numpy 로 만들면 몇 줄? | 줄 수 추측 잡담. 판단 기준이 없다. ML 코딩은 io-mlc-* 가 다룬다 |
| boost-dl-037 | 작성하는 데 몇 시간? | 같은 잡담. 답이 개인 경험 |
| boost-dl-038 | Back Propagation 은 몇 줄? | 같은 잡담. 해설 코드도 수치 미분이라 역전파가 아니다 |
| boost-dl-039 | CNN 으로 바꾸면 얼마나 추가? | 같은 잡담 |
| boost-dl-040 | TF·PyTorch 로 몇 시간? | 같은 잡담 |
| boost-dl-042 | 마지막 레이어 설명 | 앞 문항(MNIST)에 기대는 문맥 의존 문항. 단독으로는 질문이 성립하지 않는다 |
| boost-dl-043 | BCE 로 학습하고 MSE 로 보고 싶다면? | 해설이 "검증에서 MSE 를 계산한다" 한 줄. 질문 의도가 불분명하다 |
| boost-dl-009 | 볼츠만 머신 | 현행 MLE 면접에서 거의 나오지 않는 주제. 해설도 "분류나 선형 회귀 분석에 사용" 처럼 부정확하다 |
| boost-ml-025 | feature vector 란? | 정의형. 2026-12-02 숨김 기준(정의형 키워드 카드, boost-ds-* 등)과 같은 유형 |

### 6.3 재작성 제안 (숨기지 않고 `replace`/`append` 로 고침)

| 카드 | 낡거나 틀린 점 | 고칠 방향 |
|---|---|---|
| boost-dl-046 GPU 메모리 계산 | "(모델 크기 + 데이터 크기 × 배치)" 만 센다. 기울기·옵티마이저 상태·활성값이 빠져 실제의 몇 분의 일로 과소 추정 | 파라미터당 바이트(가중치·기울기·Adam m·v)와 활성값(배치·길이·층에 비례), 활성 체크포인팅. boost-dl-032-f3 과 연결 |
| boost-dl-045 GPU 두 개 쓰기 | `nn.DataParallel` 만 소개. PyTorch 문서도 DDP 를 권한다 | DDP(프로세스당 GPU, all-reduce), 모델이 안 들어가면 FSDP·텐서 병렬 |
| boost-dl-003 TF vs PyTorch | "TF = Define-and-Run 정적 그래프" 는 TF1 기준. TF2 는 기본이 즉시 실행 | TF2 eager + `tf.function`, PyTorch `torch.compile`, 생태계 차이로 갱신 |
| boost-dl-030 BN 추론 시 주의 | "학습 데이터 전체의 평균·분산을 계산" → 실제로는 학습 중 이동 평균. 문제가 묻는 코드(`model.eval()`)가 없다 | 이동 평균과 `eval()` 전환. boost-dl-028 append 와 맞춤 |
| boost-dl-041 MLP 로도 잘 될까 | "MLP 는 위치를 고려할 수 없다" 는 부정확(입력 위치마다 다른 가중치라 위치 정보는 있다). 핵심은 지역성·가중치 공유·이동 등변성의 귀납 편향 | 귀납 편향과 파라미터 수, MNIST 에서는 MLP 도 98% 안팎 |

