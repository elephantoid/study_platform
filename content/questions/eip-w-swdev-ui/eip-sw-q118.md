---
id: eip-sw-q118
topicId: eip-w-swdev-ui
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.2.2.2
choices:
- 스토리보드
- 목업
- 와이어프레임
- 메뉴 구성도
answerIndex: 2
reviewTarget:
  cardId: eip-sw-c011
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: Jesse James Garrett, The Elements of User Experience, 2nd ed. (2010) — 골격(skeleton)
    단계의 와이어프레임
- kind: other
  ref: ISO 9241-210:2019 — 설계 해법의 구체화 단계
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 4차에서 PASS (이전 회차 지적은 모두 반영)
  - 1차 P0(프로토타입 보기와 복수 정답 가능)로 그 보기를 메뉴 구성도로 바꿈
---

## 문제

UI 설계 초기에 화면의 레이아웃과 구성 요소의 위치만 선과 상자로 간단히 그려, 색상·이미지 없이 화면 구조를 빠르게 합의하는 산출물은?

## 해설

정답: ③

- ① 교재 분류에서 스토리보드는 와이어프레임에 화면 흐름·기능 설명·처리 규칙을 덧붙여 디자이너와 개발자가 참고하는 설계 문서다. 배치만 간단히 그린 구조도가 아니다.
- ② 교재 분류에서 목업은 와이어프레임에 시각 디자인을 입혀 실제 화면과 비슷하게 만든 정적 시안이다. 색·이미지 없이 구조만 잡는 단계가 아니다.
- ③ 정답. 레이아웃과 요소 배치만 보여 주는 저충실도 설계도다. 색·이미지를 넣지 않아 빨리 그리고 고칠 수 있다.
- ④ 메뉴 구성도는 화면들 사이의 계층(어떤 메뉴 아래 어떤 화면이 있는가)만 나타낸다. 한 화면 안의 요소 배치는 그리지 않는다.
