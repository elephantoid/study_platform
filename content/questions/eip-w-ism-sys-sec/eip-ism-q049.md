---
id: eip-ism-q049
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.1
choices:
- 세션 하이재킹
- 스푸핑
- 스니핑
- 분산 서비스 거부(DDoS)
answerIndex: 3
reviewTarget:
  cardId: eip-ism-c019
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

공격자가 다수의 좀비 PC를 이용해 특정 웹 서버에 대량의 요청을 동시에 보내 정상적인 서비스 이용을 어렵게 하는 공격은?

## 해설

정답: ④

- ① 세션 하이재킹은 인증된 통신 세션을 가로채 권한을 얻는 공격이다.
- ② 스푸핑은 주소나 신원 정보를 속이는 행위로, 서비스 요청을 대량 발생시키는 공격 자체를 가리키지 않는다.
- ③ 스니핑은 네트워크를 오가는 데이터를 몰래 엿듣는 행위다.
- ④ 정답. 여러 감염 시스템이 한 대상에 트래픽을 집중시켜 서비스 가용성을 떨어뜨리는 공격이다.
