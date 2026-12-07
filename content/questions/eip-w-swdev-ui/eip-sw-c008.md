---
id: eip-sw-c008
topicId: eip-w-swdev-ui
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.2.1.2
reviewTarget:
  cardId: eip-sw-c009
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

UI 지침(가이드라인)은 무엇을 정하며, 사용성 평가에서 보는 실행·평가의 차이는 무엇인가?

## 해설

**UI 지침**은 UI 표준을 실제 화면에 적용할 때 지킬 구체적 규칙이다. 화면 배치·색·글꼴·아이콘 사용법, 입력 검증과 오류 메시지 작성법, 버튼 위치와 용어, 반응형 기준, 접근성 요구(대체 텍스트, 키보드 조작, 명도 대비)를 정한다.

**UI 품질 요구사항(ISO/IEC 9126-1 기준)**: 기능성, 신뢰성, **사용성**(이해성, 학습성, 운용성, 친밀성, 사용성 준수성), 효율성, 유지보수성, 이식성. (후속 ISO/IEC 25010 은 특성 구성이 다르다.)

**사용성 평가**
- **실행의 차이(Gulf of Execution)**: 사용자가 목표를 이루려면 시스템에서 어떤 조작을 해야 하는지 파악하거나 실행하기 어려운 정도. 기능이 메뉴에 있어도 위치를 찾기 어려우면 생긴다. "어떻게 해야 하지?"
- **평가의 차이(Gulf of Evaluation)**: 시스템의 출력·상태를 사용자가 원하는 결과와 비교해 이해하기 어렵다. "제대로 된 건가?"
- 평가 방법: 휴리스틱 평가(전문가가 원칙에 비춰 점검), 사용성 테스트(실제 사용자 관찰), 설문, 아이트래킹.
