---
id: eip-db-q029
topicId: eip-w-db-sql-use
sourceId: eip-original
type: mcq
difficulty: intermediate
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.2.2.2
choices:
- WHERE 이름 = '김철수'
- WHERE 이름 LIKE '김%'
- WHERE 이름 LIKE '%수'
- WHERE 이름 BETWEEN '가' AND '나'
answerIndex: 2
reviewTarget:
  cardId: eip-db-c016
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

이름 열에 B+트리 인덱스가 있을 때 인덱스를 활용하기 가장 어려운 조건은?

## 해설

정답: ③

- ① 같은지 비교는 인덱스로 바로 찾는다.
- ② 앞부분이 고정되어 있어 범위 검색이 된다.
- ③ 정답. 앞이 와일드카드라 정렬 순서를 이용할 수 없어 전체를 훑어야 한다.
- ④ 범위 조건이라 인덱스 범위 스캔이 된다.
