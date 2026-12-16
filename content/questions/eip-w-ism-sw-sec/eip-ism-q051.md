---
id: eip-ism-q051
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.2
choices:
- 버퍼 오버플로 방지
- 교차 사이트 스크립팅(XSS) 방지
- SQL 인젝션 방지
- 세션 고정 방지
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c011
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

웹 애플리케이션에서 사용자 입력을 HTML 문맥에 맞게 인코딩하여 브라우저가 입력값을 코드로 실행하지 않게 하는 주된 목적은?

## 해설

정답: ②

- ① 버퍼 오버플로는 메모리 경계 검증과 안전한 메모리 처리가 핵심이다.
- ② 정답. HTML 문맥에 맞는 출력 인코딩은 입력이 스크립트로 해석되는 것을 막아 XSS 위험을 줄인다.
- ③ SQL 인젝션은 질의문에 입력이 섞이는 문제이며, HTML 출력 인코딩만으로 근본적으로 막을 수 없다.
- ④ 세션 고정은 세션 식별자 재발급 등 세션 관리 대책이 필요하다.
