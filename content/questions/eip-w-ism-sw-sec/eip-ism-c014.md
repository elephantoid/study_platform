---
id: eip-ism-c014
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.1.5
reviewTarget:
  cardId: eip-ism-c015
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

설계 단계의 세션 통제에서 세션 고정, 세션 정보 노출, 부적절한 세션 종료를 어떻게 예방하는가?

## 해설

**세션 통제**는 로그인 이후 사용자를 식별하는 세션을 안전하게 만들고 관리·종료하는 일이다. 행정안전부 기준에서 세션 통제는 **설계 단계** 항목이다(구현 단계의 7개 보안약점 영역이 아니다). 공유 변수에 저장한 사용자 정보가 다른 세션에 노출되는 구현상 약점은 캡슐화 영역의 '잘못된 세션에 의한 데이터 정보 노출'이다.

- **세션 고정(Session Fixation)**: 공격자가 미리 받은 세션 ID 를 피해자가 그대로 쓰게 해 로그인 뒤 그 세션을 탈취한다. 대책: **로그인 성공 시 세션 ID 를 새로 발급**하고, 로그인 전 ID 는 서버에서 무효화한다.
- **세션 하이재킹**: 탈취한 세션 ID 로 다른 사용자인 척한다. 대책: HTTPS, 쿠키의 `Secure`·`HttpOnly` 속성, 예측 불가능한 세션 ID.
- **세션 정보 노출**: 세션 ID 를 URL 에 넣거나 다른 사용자와 공유되는 변수에 저장한다. 대책: 쿠키에만 담고, 멀티스레드 환경에서 공유 변수에 사용자 정보를 두지 않는다.
- **잘못된 세션 종료**: 로그아웃해도 서버 세션이 남거나 타임아웃이 너무 길다. 대책: 로그아웃 시 서버 세션 무효화, 적절한 비활동 타임아웃.
