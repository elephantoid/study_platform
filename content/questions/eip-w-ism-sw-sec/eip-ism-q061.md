---
id: eip-ism-q061
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.2
choices:
- 경쟁 조건(TOCTOU)
- 하드코드된 중요 정보
- 크로스사이트 요청 위조
- 널 포인터 역참조
answerIndex: 3
reviewTarget:
  cardId: eip-ism-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: 'KISA·행정안전부, 소프트웨어 개발보안 가이드 (2021) — 구현 단계 보안약점 ''코드오류: 널 포인터 역참조'''
- kind: other
  ref: ISO/IEC 9899:2018 §7.22.3 — malloc 은 할당 실패 시 널 포인터를 반환
- kind: other
  ref: MITRE CWE-476 NULL Pointer Dereference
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

C 코드에서 `p = malloc(n);` 의 반환값을 검사하지 않고 곧바로 `p[0] = 0;` 처럼 사용했다. 메모리 할당이 실패하면 생기는 코드오류 유형의 보안 약점은?

## 해설

정답: ④

- ① 검사 시점과 사용 시점 사이에 자원 상태가 바뀌는 시간 및 상태 유형의 약점이다. 할당 실패와는 관계없다.
- ② 비밀번호·키를 코드에 직접 쓰는 보안 기능 유형의 약점이다.
- ③ 사용자가 의도하지 않은 요청을 보내게 하는 입력 데이터 검증 및 표현 유형의 웹 약점이다.
- ④ 정답. malloc 이 실패하면 NULL 을 돌려준다. 검사 없이 역참조하면 프로그램이 비정상 종료될 수 있다. 대책은 반환값을 NULL 과 비교한 뒤 쓰는 것이다.
