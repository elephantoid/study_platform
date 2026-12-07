---
id: eip-ism-c016
topicId: eip-w-ism-sw-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.2.2.2
reviewTarget:
  cardId: eip-ism-c017
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

코드 오류 영역의 보안 약점(널 포인터 역참조, 자원 해제, 해제된 자원 사용, 초기화되지 않은 변수, 역직렬화)은 무엇인가?

## 해설

프로그래밍 실수로 생기는 약점이다. 서비스 거부나 임의 코드 실행으로 이어질 수 있다.

- **널 포인터 역참조**: 널인 참조를 사용해 프로그램이 멈춘다. 대책: 사용 전 널 검사.
- **부적절한 자원 해제**: 파일·소켓·DB 연결을 닫지 않아 자원이 고갈된다. 대책: `finally`·`try-with-resources`·`with` 로 반드시 해제.
- **해제된 자원 사용(Use After Free)**: 이미 해제한 메모리를 다시 써서 예측 불가능하게 동작한다.
- 참고: 메모리 버퍼 오버플로와 정수형 오버플로는 행정안전부 보안약점 기준에서 '입력데이터 검증 및 표현' 영역으로 분류한다(교재에 따라 코드 오류로 설명하기도 한다).
- **초기화되지 않은 변수 사용**, **신뢰할 수 없는 데이터의 역직렬화**.
