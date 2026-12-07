---
id: eip-sw-c007
topicId: eip-w-swdev-ui
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.2.1.1
reviewTarget:
  cardId: eip-sw-c008
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

UI 의 유형(CLI·GUI·NUI·VUI·OUI)과 UI 설계 원칙은 무엇인가?

## 해설

**UI 유형**
- **CLI**: 텍스트 명령어 입력(터미널).
- **GUI**: 창·아이콘·메뉴 같은 그래픽 요소를 마우스·키보드·터치 등으로 조작한다.
- **NUI**: 터치·제스처 같은 사람의 자연스러운 동작.
- **VUI**: 음성으로 조작(음성 비서).
- **OUI**: 사물의 물리적 형태를 활용하는 유기적 인터페이스. 예: 화면을 접거나 구부리는 동작을 입력으로 받아 표시 내용을 바꾼다(IoT 는 관련 기술로 함께 소개된다).

**UI 설계 원칙**

| 원칙 | 뜻 | 세부 |
|---|---|---|
| **직관성** | 누구나 쉽게 이해하고 쓴다 | 쉬운 검색, 사용성, 일관성 |
| **유효성** | 사용자의 목적을 정확하게 달성한다 | |
| **학습성** | 누구나 쉽게 배우고 익힌다 | 쉽게 기억, 빠른 학습 |
| **유연성** | 사용자의 요구를 최대한 수용하고 실수를 최소화한다 | 오류 예방, 실수 포용, 오류 감지 |

**UI 표준**: 조직 전체 서비스에서 지킬 공통 조작 방법과 화면 규칙(배치, 색상, 글꼴, 용어, 오류 메시지 형식). 접근성 표준으로 웹 콘텐츠 접근성 지침(WCAG, 한국 KWCAG)이 있다.
