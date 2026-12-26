---
id: eip-ism-q050
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.1
choices:
- 해시 함수
- 대칭키 암호
- 공개키 암호
- 전자서명
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c015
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

같은 비밀키를 이용해 데이터를 암호화하고 복호화하는 방식에 해당하는 것은?

## 해설

정답: ②

- ① 해시 함수는 입력을 고정 길이 값으로 변환하며 일반적으로 복호화할 수 없다.
- ② 정답. 대칭키 암호는 암호화와 복호화에 동일한 비밀키를 사용한다.
- ③ 공개키 암호는 공개키와 개인키로 이루어진 키 쌍을 사용한다.
- ④ 전자서명은 메시지의 무결성과 서명자 인증 등을 제공하며, 같은 비밀키로 암·복호화하는 방식이 아니다.
