---
id: eip-ism-q059
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.2.1
choices:
- wtmp
- secure
- btmp
- utmp
answerIndex: 0
reviewTarget:
  cardId: eip-ism-c024
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: Linux man-pages utmp(5), last(1), lastb(1), https://man7.org/linux/man-pages/man5/utmp.5.html
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 4차에서 PASS (이전 회차 지적은 모두 반영)
---

## 문제

리눅스에서 사용자의 로그인·로그아웃 이력과 시스템 재부팅 기록을 누적해 저장하고, last 명령으로 확인하는 바이너리 로그 파일은?

## 해설

정답: ①

- ① 정답. /var/log/wtmp 에 로그인·로그아웃·재부팅 이력이 누적되고 last 명령으로 읽는다.
- ② secure 는 인증 관련 메시지를 남기는 텍스트 로그(RHEL 계열 /var/log/secure)다. last 명령이 읽는 바이너리 파일이 아니다.
- ③ btmp 는 실패한 로그인 시도를 기록하고 lastb 명령으로 본다.
- ④ utmp 는 현재 상태(지금 로그인해 있는 세션 등)를 담는 파일이라 지난 이력이 쌓이지 않는다. who 명령이 읽는다.
