---
id: eip-ism-q053
topicId: eip-w-ism-itpm
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.2.1
choices:
- 하이퍼바이저
- 서버리스 컴퓨팅
- 데이터 웨어하우스
- 컨테이너
answerIndex: 3
reviewTarget:
  cardId: eip-ism-c003
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

가상 머신마다 별도의 운영체제를 설치하는 대신, 호스트 운영체제의 커널을 공유하면서 애플리케이션 실행 환경을 격리하는 기술은?

## 해설

정답: ④

- ① 하이퍼바이저는 가상 머신을 생성하고 관리하는 가상화 계층이다.
- ② 서버리스 컴퓨팅은 서버 관리 부담을 줄이고 필요에 따라 코드를 실행하는 클라우드 실행 모델이다.
- ③ 데이터 웨어하우스는 분석을 위해 데이터를 통합·저장하는 시스템이다.
- ④ 정답. 컨테이너는 호스트 커널을 공유하면서 프로세스와 실행 환경을 격리한다.
