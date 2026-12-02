---
id: boost-algo-016
topicId: algorithm
sourceId: boost-ai-tech-interview
type: concept
difficulty: intermediate
roles:
- mle
- agent
reviewTarget:
  noteId: boost-algo-index
status: draft
generation:
  by: claude-code
  model: rule-based/extract_interview@1 + claude-opus-5-5
  at: '2026-12-02'
followUps:
- id: boost-algo-016-f1
  order: 1
  promptMd: 다익스트라가 음수 간선에서 틀리는 반례를 들어 보세요. 거리가 줄 때마다 노드를 다시 넣는 위의 우선순위 큐 구현도 같은 반례에서 틀리나요?
  hintKo: 거리를 확정하는 순간 어떤 가정을 하는지 생각해 보세요. 다시 넣는 구현은 그 가정을 쓰지 않습니다.
  rubricKeywords:
  - '거리 확정의 근거: 남은 간선이 0 이상이라 더 짧아질 수 없음'
  - '반례: A→B 2, A→C 3, C→B −2'
  - visited로 확정하는 구현은 B를 2로 확정해 틀림
  - 다시 넣는 구현은 음수 사이클이 없으면 답은 맞지만 재처리로 최악 지수 시간
  - 음수 간선은 벨만-포드
  modelAnswerKo: '다익스트라는 꺼낸 노드의 거리를 확정합니다. 남은 간선이 모두 0 이상이면 다른 경로를 거쳐 와도 더 짧아질 수 없다는 것이 근거입니다. A→B 2, A→C 3, C→B −2인 그래프에서 A부터 시작하면 B(2)를 먼저 꺼내 확정하지만, 실제 최단 거리는 A→C→B의 1입니다. visited로 확정하는 구현은 C를 처리할 때 B를 이미 방문했으므로 갱신하지 않아 2를 답합니다.


    위의 우선순위 큐 구현은 확정을 하지 않고, 거리가 줄면 다시 넣습니다. 그래서 이 예에서는 C를 처리할 때 B를 1로 갱신해 다시 넣고 답이 맞습니다. 음수 사이클이 없으면 결국 맞는 답을 내지만, 한 노드가 여러 번 다시 처리될 수 있어 최악에는 지수 시간이 걸리고 $O(E \log V)$ 보장이 없습니다. 음수 간선이 있으면 $O(VE)$인 벨만-포드를 쓰는 것이 맞습니다.'
  maxScore: 10
- id: boost-algo-016-f2
  order: 2
  promptMd: $O(V^2)$ 배열 구현과 $O(E \log V)$ 힙 구현 중 무엇을 고르겠습니까? 간선 수에 따라 답하고, 위 코드처럼 힙에 같은 노드가 여러 번 들어가도 괜찮은 이유도 설명하세요.
  hintKo: 희소 그래프와 밀집 그래프에서 $E$를 $V$로 나타내 보세요. heapq에는 우선순위를 낮추는(decrease-key) 연산이 없습니다.
  rubricKeywords:
  - 희소 그래프(E = O(V))는 힙 O(V log V)가 유리
  - 밀집 그래프(E ≈ V^2)는 힙 O(V^2 log V)보다 배열 O(V^2)
  - decrease-key 대신 새 항목을 넣고 꺼낼 때 오래된 항목을 버림(lazy deletion)
  - 힙 크기는 O(E)라 log E = O(log V)
  modelAnswerKo: '간선이 적은 희소 그래프($E = O(V)$)에서는 힙 구현이 $O(V \log V)$로 훨씬 빠릅니다. 간선이 $V^2$에 가까운 밀집 그래프에서는 힙 구현이 $O(V^2 \log V)$가 되어, 매번 배열에서 최솟값을 선형으로 찾는 $O(V^2)$ 구현이 낫습니다. 대략 $E$가 $V^2/\log V$보다 크면 배열 구현을 고릅니다.


    heapq는 이미 들어간 항목의 우선순위를 낮출 수 없으므로, 거리가 줄면 새 항목을 하나 더 넣습니다. 같은 노드의 항목이 여러 개 생기지만 가장 작은 거리의 항목이 먼저 나오고, 나중에 나오는 오래된 항목은 `distance[now] < dist`로 걸러 버립니다. 항목은 갱신할 때만 생기므로 $O(E)$개이고 $\log E \le 2 \log V$라 복잡도는 $O(E \log V)$로 유지됩니다.'
  maxScore: 10
- id: boost-algo-016-f3
  order: 3
  promptMd: 최단 거리뿐 아니라 실제 경로도 출력해야 합니다. 위 코드를 어떻게 바꾸겠습니까? 목적지가 하나뿐이라면 언제 탐색을 일찍 멈출 수 있나요?
  hintKo: 거리를 갱신하는 순간 무엇을 같이 기록하면 될지, 목적지의 거리가 확정되는 시점이 언제인지 생각해 보세요.
  rubricKeywords:
  - 갱신할 때 prev[다음 노드] = 현재 노드 기록
  - 목적지에서 prev를 따라 거꾸로 올라간 뒤 뒤집음
  - 목적지를 힙에서 처음 꺼낼 때 거리가 확정되어 멈춰도 됨
  - 음수 간선이 없다는 전제가 있어야 함
  modelAnswerKo: '`distance[to_other[0]] = cost`로 거리를 갱신하는 곳에서 `prev[to_other[0]] = now`도 함께 기록합니다. 탐색이 끝나면 목적지에서 시작해 `prev`를 따라 시작 노드까지 거슬러 올라간 뒤 순서를 뒤집으면 경로가 됩니다. 갱신될 때마다 덮어쓰므로 마지막 값이 최단 경로의 직전 노드입니다.


    목적지가 하나라면 그 노드를 힙에서 처음 꺼내는(그리고 오래된 항목이 아닌) 순간 멈춰도 됩니다. 간선이 모두 0 이상이라 이후에 꺼낼 노드들은 거리가 같거나 더 커서 목적지를 더 짧게 만들 수 없기 때문입니다. 이 조기 종료도 음수 간선이 없다는 전제에서만 맞습니다.'
  maxScore: 10
---

## 문제

다익스트라 알고리즘은 어떻게 동작하나요? 음수 가중치 간선이 있으면 왜 쓸 수 없고, 우선순위 큐를 쓰면 시간 복잡도가 어떻게 되나요?

## 해설

**한 노드**에서 **다른 모든 노드**까지의 최단 거리를 구하는 최단 경로 알고리즘으로 그리디 알고리즘을 사용한다. 단, cost (거리) 는 반드시 음수가 없어야 한다. 이러한 특성 때문에 GPS 길찾기 등에 응용된다.

기본 다익스트라 알고리즘은 출발 노드에서 다른 노드로 가는 최단 거리를 기록하는 최단 거리 테이블과 해당 노드 방문 여부를 살피는 visited 테이블을 사용한다.

> **동작 방식**

최단 거리 테이블에 출발 노드는 0, 나머지 노드는 INF 로 초기화한다.

1. 먼저 출발 노드를 방문(visited[start] = True)하고 출발 노드에서 갈 수 있는 다른 노드들까지의 거리를 최단 거리 테이블에 기록한다.
2. 아직 방문하지 않은 노드 중 최단 거리 테이블의 값이 가장 작은 노드를 방문한다(visited에 기록).
3. 해당 노드와 연결된 노드 중 방문하지 않은 노드에 대해 현재까지 거리 + 방문하지 않은 노드까지 거리가 최단 거리 테이블의 거리보다 짧다면 최단 거리 테이블을 갱신한다.
4. 모든 노드에 방문할 때까지 2 와 3 과정을 반복한다.

위 알고리즘의 시간 복잡도는 $O(V^2)$ ($V$ : 노드 개수) 이다. 모든 노드에 대해 방문하고 테이블을 모두 살펴보기 때문이다. 이를 개선하기 위해 최단 거리를 찾을 때 `우선순위 큐`를 사용하고 큐에서 꺼낸 거리보다 최단거리 테이블의 값이 더 작다면 방문한 것으로 간주한다. `우선순위 큐`를 사용한 시간 복잡도는 $O(E \log V)$ ($V$: 노드 개수, $E$: 엣지 개수) 이다.

```python
import heapq
import sys
input = sys.stdin.readline
INF = float("inf")

# 노드 개수, 간선 개수 입력받기
n, m = map(int, input().split())
# 시작 노드 번호 입력받기
start = int(input())
# 각 노드에 연결되어 있는 노드에 대한 정보를 담는 리스트 만들기
graph = [[] for i in range(n+1)]
# 최단 거리 테이블을 모두 무한으로 초기화
distance = [INF] * (n+1)

# 모든 간선 정보 입력받기
for _ in range(m):
    a, b, c = map(int, input().split())
    # a 번 노드에서 b 번 노드로 가는 비용이 c 라는 의미
    graph[a].append((b, c))

def dijkstra(start):
    q = []
    # 시작 노드로 가기 위한 최단 경로는 0 으로 설정하여, 큐에 삽입
    heapq.heappush(q, (0, start))
    distance[start] = 0
    while q: # 큐가 비어있지 않다면
        # 가장 최단 거리가 짧은 노드에 대한 정보 꺼내기
        dist, now = heapq.heappop(q)
        # 현재 노드가 이미 처리된 적이 있는 노드면 무시
        if distance[now] < dist:
            continue
        # 현재 노드와 연결된 다른 인접한 노드들을 확인
        for to_other in graph[now]:
            cost = dist + to_other[1]
            if distance[to_other[0]] > cost:
                distance[to_other[0]] = cost
                heapq.heappush(q, (cost, to_other[0]))

# 다익스트라 알고리즘 수행
dijkstra(start)

# 모든 노드로 가기 위한 최단 거리를 출력
for i in range(1, n+1):
    # 도달할 수 없는 경우, 무한으로 출력
    if distance[i] == INF:
        print("INFINITY")
    else:
        print(distance[i])
```

**References**
- [Shortest Path - Heath.log](https://velog.io/@dldydldy75/Shortest-Path)
- [이것이 코딩테스트다 - 나동빈](https://book.naver.com/bookdb/book_detail.nhn?bid=16439154)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **음수 간선에서 틀리는 이유**: 꺼낸 노드의 거리를 확정하는 근거는 "남은 간선이 모두 0 이상이라 나중에 더 짧아질 수 없다"는 것이다. 음수 간선이 있으면 이 근거가 깨진다. 예를 들어 A→B 2, A→C 3, C→B −2인 그래프에서 visited로 거리를 확정하는 기본 구현은 B를 2로 확정하고 실제 최단 거리 1(A→C→B)을 놓친다.
- **위 우선순위 큐 구현의 경우**: 거리가 줄 때마다 다시 넣는 방식이라 음수 사이클만 없으면 답은 맞게 나온다. 하지만 같은 노드를 여러 번 다시 처리하게 되어 최악에는 지수 시간이 걸리고 $O(E \log V)$ 보장이 사라진다. 음수 간선이 있으면 벨만-포드를 쓴다.
- **$O(E \log V)$의 근거**: 거리를 갱신할 때만 push하므로 힙에 들어가는 항목은 $O(E)$개이고, 한 번의 push·pop은 $O(\log E) = O(\log V)$이다($E \le V^2$). 이미 처리한 노드의 오래된 항목은 `distance[now] < dist`에서 버린다.
- **밀집 그래프**: $E \approx V^2$이면 힙 구현은 $O(V^2 \log V)$라 배열에서 최솟값을 찾는 $O(V^2)$ 구현이 낫다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「Dijkstra」_
