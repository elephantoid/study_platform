---
id: eip-ism-q062
topicId: eip-w-ism-itpm
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.2.2
choices:
- 캡슐화
- 시간 및 상태
- 네트워크 대역폭 관리
- API 오용
answerIndex: 2
reviewTarget:
  cardId: eip-ism-c004
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: KISA·행정안전부, 소프트웨어 개발보안 가이드 (2021) — 구현 단계 보안약점 7개 유형
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 1차에서 PASS
---

## 문제

행정안전부·KISA 소프트웨어 개발보안 가이드의 구현 단계 보안약점 유형(7개)에 해당하지 않는 것은?

## 해설

정답: ③

- ① 중요 데이터·기능을 제대로 감추지 못해 생기는 약점을 다루는 유형으로 7개 유형에 들어 있다.
- ② 동시 실행 환경의 경쟁 조건 등을 다루는 유형으로 7개 유형에 들어 있다.
- ③ 정답. 7개 유형은 입력데이터 검증 및 표현, 보안기능, 시간 및 상태, 에러처리, 코드오류, 캡슐화, API 오용이다. 대역폭 관리는 들어 있지 않다.
- ④ 의도와 다르게 API 를 쓰거나 위험한 API 를 쓰는 약점을 다루는 유형으로 7개 유형에 들어 있다.
