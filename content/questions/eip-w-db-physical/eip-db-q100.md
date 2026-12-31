---
id: eip-db-q100
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.4.1
choices:
- 테이블에 기본키를 정의할 수 없게 된다
- 같은 데이터가 여러 곳에 저장되어, 입력·수정·삭제 때 일관성을 유지하는 비용과 이상 현상 위험이 커진다
- 반드시 제1정규형을 위반하게 된다
- 조인이 늘어 조회가 느려진다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c043
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: Elmasri, Navathe, Fundamentals of Database Systems, 7th ed. (2016) — 정규화·갱신
    이상과 반정규화의 비용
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

조회 성능을 높이려고 반정규화를 적용했을 때 생기는 부작용으로 가장 적절한 것은?

## 해설

정답: ②

- ① 반정규화를 해도 테이블마다 기본키를 정의할 수 있다. 반정규화는 키 정의를 막지 않는다.
- ② 정답. 중복 칼럼·파생 칼럼 추가나 1:N 관계 테이블 병합 같은 반정규화는 중복을 들인다. 그래서 갱신할 곳이 늘고, 한 곳만 고치면 불일치(갱신 이상)가 생길 수 있다.
- ③ 반정규화는 대개 2NF·3NF 수준에서 중복을 허용하는 것이다. 원자값 조건(1NF)을 반드시 깨는 것은 아니다.
- ④ 반정규화의 목적은 조회 성능 향상이고, 테이블 병합·중복 칼럼 추가처럼 대개 조인을 줄이는 방향이다. 수직 분할처럼 조인이 생기는 기법도 있지만, 조인 증가는 반정규화의 대표 부작용이 아니다.
