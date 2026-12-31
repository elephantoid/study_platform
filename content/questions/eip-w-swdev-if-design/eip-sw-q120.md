---
id: eip-sw-q120
topicId: eip-w-swdev-if-design
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.4.2.1
choices:
- '8'
- '16'
- '56'
- '28'
answerIndex: 3
reviewTarget:
  cardId: eip-sw-c022
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: formula
  ref: 완전 연결 링크 수 n(n−1)/2
- kind: other
  ref: Gregor Hohpe, Bobby Woolf, Enterprise Integration Patterns (2003) — Point-to-Point
    연결과 중앙 집중(허브) 방식
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 3차에서 PASS (이전 회차 지적은 모두 반영)
  - 1차 P0(양방향 조건 누락)을 지문에 넣어 해소. 정답은 test_eip_code.py 가 n(n−1)/2 로 재계산
---

## 문제

연계할 시스템이 8개이고, EAI 를 Point-to-Point 방식으로 구축해 모든 시스템을 서로 1:1 로 직접 연결한다. 연결(링크) 하나로 양방향 통신을 할 때 필요한 연결의 수는?

## 해설

정답: ④

- ① 시스템마다 중앙 허브와 하나씩 연결하는 Hub & Spoke 방식의 연결 수(n = 8)다.
- ② 시스템마다 2개씩 연결된다고 보고 2n 으로 센 값이다. 완전 연결에서는 시스템마다 나머지 7개와 연결되고(8×7), 링크 하나를 양 끝에서 두 번 세지 않도록 2로 나눈다.
- ③ n(n−1) = 56 은 방향을 구분해 같은 연결을 두 번 센 값이다. 지문에서 연결 하나로 양방향 통신을 한다고 했다.
- ④ 정답. 서로 다른 두 시스템마다 연결이 하나씩 필요하므로 n(n−1)/2 = 8×7/2 = 28이다.
