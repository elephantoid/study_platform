---
id: eip-ism-q063
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.2
choices:
- 티켓에 유효 시간이 있어 참여 시스템들의 시각이 맞아야 한다
- 사용자의 비밀번호를 네트워크로 그대로 보내지 않는다
- 공개키 암호를 기본으로 써서 KDC 없이 클라이언트와 서버가 직접 상호 인증한다
- KDC 는 인증 서버(AS)와 티켓 발급 서버(TGS)로 이루어진다
answerIndex: 2
reviewTarget:
  cardId: eip-ism-c020
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: IETF RFC 4120 The Kerberos Network Authentication Service (V5) — §1 개요, 시각
    동기화
- kind: other
  ref: IETF RFC 4556 PKINIT (Kerberos 초기 인증의 공개키 확장)
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 2~4차 모두 정답 유일성 통과(P0 없음). 해설 P1 은 회차마다 반영
  - 1차에서 공개된 복원 모의고사 문항과 구성이 비슷하다는 지적을 받아 '옳지 않은 것' 형식으로 새로 썼다. 4차 P1(괄호 표현 1곳)은 반영했고
    그 뒤 재검수는 하지 않았다
---

## 문제

서버 인증에 쓰는 Kerberos 에 대한 설명으로 옳지 않은 것은?

## 해설

정답: ③

- ① 옳다. 티켓과 인증자에 시각이 들어가므로 허용 편차(보통 몇 분)를 넘게 시계가 어긋나면 인증이 실패한다. 재전송 방지에는 이 시각 검사와 재전송 캐시 같은 수단을 함께 쓴다.
- ② 옳다. 비밀번호에서 만든 키는 사전 인증·KDC 응답 복호화 같은 암호 연산에 쓸 뿐, 비밀번호 자체는 전송하지 않는다.
- ③ 정답. 옳지 않다. Kerberos 는 대칭키 암호를 기본으로 쓰고, 신뢰하는 제3자인 KDC 가 발급한 티켓으로 인증한다(공개키는 PKINIT 같은 사전 인증 확장에서 선택적으로 쓴다).
- ④ 옳다. AS 가 TGT 를 발급하고, TGS 가 TGT 를 받아 서비스 티켓을 발급한다.
