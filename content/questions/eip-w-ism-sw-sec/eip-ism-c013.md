---
id: eip-ism-c013
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.4
reviewTarget:
  cardId: eip-ism-c014
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

에러 처리 영역의 보안 약점(오류 메시지 정보 노출, 오류 상황 대응 부재)은 무엇인가?

## 해설

오류를 **잘못 처리하거나 처리하지 않아서** 생기는 약점이다.

- **오류 메시지를 통한 정보 노출**: 스택 트레이스, SQL 문, 파일 경로, 서버 버전 같은 내부 정보를 사용자에게 그대로 보여 주면 공격자가 시스템 구조를 알아낸다. 대책: 사용자에게는 일반적인 메시지만 보이고 상세 내용은 서버 로그에만 남긴다.
- **오류 상황 대응 부재**: 예외를 잡고 아무것도 하지 않아(`catch {}`) 프로그램이 잘못된 상태로 계속 실행된다.
- **부적절한 예외 처리**: 너무 넓은 예외(`catch (Exception e)`)로 서로 다른 오류를 뭉뚱그려 처리해 원인을 놓친다.

원칙: 예외는 구체적으로 잡고, 실패하면 안전한 상태로(fail safe) 끝내고, 원인을 로그에 남긴다.
