---
id: eip-ism-c017
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.3
reviewTarget:
  cardId: eip-ism-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

캡슐화 영역의 보안 약점(잘못된 세션에 의한 정보 노출, 디버그 코드, private 배열 반환·할당)은 무엇인가?

## 해설

**캡슐화** 약점은 중요한 데이터나 기능을 **충분히 감추지 못해** 생긴다.

- **잘못된 세션에 의한 데이터 정보 노출**: 멀티스레드 환경(서블릿 등)에서 여러 요청이 공유하는 멤버 변수에 사용자 정보를 저장해 다른 사용자에게 노출된다.
- **제거되지 않고 남은 디버그 코드**: 개발용 출력·우회 코드가 배포본에 남아 정보를 노출하거나 인증을 우회하게 한다.
- **Public 메서드로부터 반환된 Private 배열**: private 배열의 참조를 그대로 돌려주면 밖에서 내용을 바꿀 수 있다. 대책: 복사본을 돌려준다.
- **Private 배열에 Public 데이터 할당**: 외부에서 받은 배열 참조를 그대로 저장하면 외부에서 내부 상태를 바꿀 수 있다. 대책: 복사해서 저장한다.
