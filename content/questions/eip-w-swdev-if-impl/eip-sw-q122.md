---
id: eip-sw-q122
topicId: eip-w-swdev-if-impl
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.9.2.1
choices:
- 세션 ID
- CRC 체크섬
- 메시지 인증 코드(MAC)
- 디지털 워터마크
answerIndex: 2
reviewTarget:
  cardId: eip-sw-c061
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: 'IETF RFC 2104 HMAC: Keyed-Hashing for Message Authentication'
- kind: other
  ref: NIST FIPS 198-1 The Keyed-Hash Message Authentication Code (HMAC)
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

연계 데이터가 전송 중에 위·변조되지 않았는지 수신 측이 확인할 수 있도록, 송신 측이 데이터와 공유 비밀키로 계산해 함께 보내는 값은?

## 해설

정답: ③

- ① 세션 ID 는 사용자 세션을 구분하는 식별자다. 메시지 내용의 무결성을 검증하지 않는다.
- ② CRC 는 키 없이 계산하므로 우연한 전송 오류는 잡지만, 공격자가 데이터를 바꾸고 CRC 를 다시 계산하면 막지 못한다.
- ③ 정답. 비밀키와 메시지로 계산한 값이라 키가 없는 공격자는 메시지를 바꾼 뒤 맞는 값을 다시 만들 수 없다. 무결성과 송신자 인증을 함께 준다(예: HMAC).
- ④ 워터마크는 이미지·영상 같은 콘텐츠 안에 정보를 숨겨 넣는 기술이다. 송수신 측이 공유 비밀키로 계산해 메시지에 붙이는 검증 값이 아니다.
