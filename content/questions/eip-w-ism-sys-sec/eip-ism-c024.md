---
id: eip-ism-c024
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.2.1
reviewTarget:
  cardId: eip-ism-c025
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

보안을 위한 로그 분석은 어떻게 하며, 리눅스의 주요 로그 파일은 무엇인가?

## 해설

**로그 분석**은 시스템·응용·보안 장비가 남긴 기록을 모아 침입 흔적, 비정상 행위, 장애 원인을 찾는 일이다. 로그는 위변조되지 않게 별도 서버에 모으고(중앙 로그 서버·SIEM) 보존 기간을 정한다. 분석할 때는 시각을 맞춘 뒤 시각·계정·출발지 IP 같은 공통 항목으로 여러 로그를 대조한다(예: 로그인 실패가 반복된 뒤 같은 계정이 성공했다면 인증 로그와 방화벽 로그를 함께 본다).

**리눅스·유닉스 주요 로그**

| 로그 | 내용 | 확인 방법 |
|---|---|---|
| **wtmp** | 로그인·로그아웃 이력, 재부팅 기록 | `last` |
| **utmp** | 현재 로그인한 사용자 | `who`, `w` |
| **btmp** | **실패한** 로그인 시도 | `lastb` |
| **lastlog** | 사용자별 마지막 로그인 | `lastlog` |
| **messages / syslog** | 시스템 전반의 메시지 | 텍스트 |
| **secure / auth.log** | 인증·원격 접속(sshd 등) 기록 | 텍스트 |
| **xferlog** | FTP 파일 전송 기록 | 텍스트 |

`wtmp`·`utmp`·`btmp` 는 바이너리라 명령으로 본다. 윈도우는 이벤트 뷰어의 응용 프로그램·보안·시스템 로그를 쓴다.
