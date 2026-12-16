---
id: eip-pl-q067
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.2.3
choices:
- 192.168.5.77
- 192.168.5.255
- 192.168.5.63
- 192.168.5.127
answerIndex: 3
reviewTarget:
  cardId: eip-pl-c025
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

IP 주소가 `192.168.5.77/26`인 호스트가 속한 네트워크의 브로드캐스트 주소는?

## 해설

정답: ④

- ① 호스트의 개별 주소이며 브로드캐스트 주소가 아니다.
- ② /24 네트워크의 브로드캐스트 주소로, 해당 /26 서브넷의 주소가 아니다.
- ③ 주소 범위가 192.168.5.0부터 192.168.5.63인 앞 서브넷의 브로드캐스트 주소이다.
- ④ 정답. /26은 한 블록에 64개 주소를 가지며, 192.168.5.77은 192.168.5.64~127 범위에 속한다. 이 범위의 마지막 주소가 브로드캐스트 주소이다.
