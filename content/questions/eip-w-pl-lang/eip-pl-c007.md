---
id: eip-pl-c007
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.1.2
reviewTarget:
  cardId: eip-pl-c008
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

자료구조(배열·연결 리스트·스택·큐·데크·트리·그래프)의 특징은 무엇인가?

## 해설

| 구조 | 특징 |
|---|---|
| **배열** | 연속 메모리. 인덱스로 O(1) 접근. 중간 삽입·삭제는 O(n) |
| **연결 리스트** | 노드가 포인터로 이어짐. 탐색 O(n). 이중 연결이면 대상 노드를, 단일 연결이면 직전 노드를 알 때 삽입·삭제 O(1) |
| **스택** | **LIFO**(후입선출). push·pop. 함수 호출, 괄호 검사, 후위 표기 계산 |
| **큐** | **FIFO**(선입선출). 앞(front)에서 삭제, 뒤(rear)에서 삽입. 작업 대기열, BFS |
| **데크(Deque)** | 양쪽 끝에서 삽입·삭제 |
| **트리** | 계층 구조. 노드 n 개면 간선 n−1 개. 이진 트리 순회: 전위(Root-L-R), 중위(L-Root-R), 후위(L-R-Root) |
| **그래프** | 정점과 간선. 방향·무방향. 무방향 완전 그래프의 간선 수는 n(n−1)/2 |

선형 구조: 배열, 리스트, 스택, 큐, 데크. 비선형 구조: 트리, 그래프.
**표기법 변환**: 중위 `A + B * C` → 후위 `A B C * +` → 전위 `+ A * B C`.
