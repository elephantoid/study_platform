---
id: eip-ism-q057
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.1
choices:
- 폭포수 모델
- 침투 테스트(Penetration Test)
- Secure SDLC
- 역공학(Reverse Engineering)
answerIndex: 2
reviewTarget:
  cardId: eip-ism-c010
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: claude-code
  model: claude-sonnet-5-5
  verdict: pass
  reasons:
  - '2차 재검수: Gemini 1차 지적 반영본 확인 (Gemini 주간 한도로 코디네이터 결정에 따라 Sonnet)'
  at: '2026-12-17'
---

## 문제

요구사항 분석부터 설계, 구현, 시험, 유지보수까지 소프트웨어 개발 전 과정에 보안 활동을 넣어 취약점을 미리 제거하는 개발 접근 방식은?

## 해설

정답: ③

- ① 폭포수 모델은 개발 단계를 순차적으로 진행하는 생명주기 모델이며 보안 통합을 뜻하지 않는다.
- ② 침투 테스트는 완성된 시스템을 공격자 입장에서 점검하는 활동 하나다. 개발 전 과정에 보안을 넣는 접근이 아니다.
- ③ 정답. Secure SDLC는 요구사항부터 설계, 구현, 시험, 운영까지 보안 활동을 개발 생명주기에 통합한다.
- ④ 역공학은 완성된 소프트웨어를 분석해 설계·구조를 거꾸로 알아내는 기법이다.
