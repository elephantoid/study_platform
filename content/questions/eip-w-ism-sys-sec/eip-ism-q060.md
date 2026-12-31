---
id: eip-ism-q060
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.2.3
choices:
- 퍼징(Fuzzing)
- 정적 분석
- 코드 인스펙션
- 위험 분석
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c026
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: ISO/IEC/IEEE 29119-1:2022 — fuzz testing 정의
- kind: other
  ref: 'Michael Sutton, Adam Greene, Pedram Amini, Fuzzing: Brute Force Vulnerability
    Discovery (2007)'
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 2차에서 PASS (이전 회차 지적은 모두 반영)
---

## 문제

프로그램에 무작위로 만들거나 변형한 비정상 입력을 대량으로 넣어 실행하면서, 충돌·예외·메모리 오류를 일으키는 결함을 찾는 취약점 분석 기법은?

## 해설

정답: ①

- ① 정답. 입력을 자동 생성·변형해 대량으로 넣고 비정상 동작을 관찰하는 동적 분석 기법이다.
- ② 정적 분석은 프로그램을 실행하지 않고 소스 코드나 바이너리를 분석한다. 입력을 넣어 실행하지 않는다.
- ③ 코드 인스펙션은 사람이 정해진 절차로 코드를 읽으며 결함을 찾는 검토 기법이다.
- ④ 위험 분석은 자산·위협·취약점을 평가해 위험 수준을 정하는 관리 활동이다. 프로그램에 입력을 넣는 기법이 아니다.
