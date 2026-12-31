---
id: eip-db-q099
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
- 삽입·삭제 이상이 새로 생긴다
- 데이터 중복이 늘어 저장 공간이 커진다
- 테이블 수가 줄어 조인이 줄어든다
- 데이터 중복과 갱신 이상은 줄지만, 테이블 수가 늘어 같은 정보를 읽을 때 조인이 늘 수 있다
answerIndex: 3
reviewTarget:
  cardId: eip-db-c043
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-31'
basis:
- kind: other
  ref: Elmasri, Navathe, Fundamentals of Database Systems, 7th ed. (2016) — 갱신 이상과
    정규형, Denormalization
- kind: other
  ref: Silberschatz et al., Database System Concepts, 7th ed. (2019) — Denormalization
    for performance
review:
  by: codex
  model: gpt-6.2-sol
  verdict: pass
  at: '2026-12-31'
  reasons:
  - Codex gpt-6.2-sol(codex exec 직접 호출, ai-harness 원장 밖) 교차 검수 2026-12-31. 생성 claude-opus-5-5
    와 다른 계열
  - 3차에서 PASS (이전 회차 지적은 모두 반영)
  - 1차 P0(지문이 정답을 풀어 씀·세세항목 불일치)로 문항을 정규화 효과로 새로 씀
---

## 문제

반정규화를 검토하기 전에, 하나의 테이블을 제3정규형까지 분해해 정규화 수준을 높였다. 일반적으로 나타나는 변화로 옳은 것은?

## 해설

정답: ④

- ① 삽입·삭제 이상은 정규화로 없애려는 대상이다. 정규화 수준을 높이면 줄어든다.
- ② 정규화는 중복을 없애는 방향이다. 중복이 늘어나는 것은 반정규화의 결과다.
- ③ 정규화는 테이블을 나누는 과정이라 테이블 수가 늘어난다. 테이블을 합쳐 조인을 줄이는 쪽은 반정규화다.
- ④ 정답. 부분·이행 함수 종속 때문에 여러 행에 되풀이되던 값이 분해된 테이블로 옮겨져 중복과 이상 현상이 준다(3NF 에도 일부 중복은 남을 수 있다). 대신 원래 한 테이블에서 읽던 정보를 조인으로 다시 모아야 한다. 이 조인 비용이 반정규화를 검토하는 이유다.
