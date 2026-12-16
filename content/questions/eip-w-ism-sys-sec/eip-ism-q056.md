---
id: eip-ism-q056
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.2.2
choices:
- 웹 방화벽(WAF)
- 보안 정보 및 이벤트 관리(SIEM)
- 안티바이러스
- 침입 방지 시스템(IPS)
answerIndex: 2
reviewTarget:
  cardId: eip-ism-c025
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

조직 내부의 PC와 서버에 설치되어 악성코드 감염 여부를 확인하고 감염된 파일을 격리하거나 제거하는 보안 솔루션은?

## 해설

정답: ③

- ① WAF는 웹 애플리케이션으로 들어오는 HTTP 요청을 검사하고 공격을 차단한다.
- ② SIEM은 다양한 시스템의 로그와 이벤트를 수집·분석한다.
- ③ 정답. 안티바이러스는 악성코드를 탐지하고 격리·삭제하는 엔드포인트 보안 솔루션이다.
- ④ IPS는 네트워크 트래픽을 분석해 침입 시도를 차단한다.
