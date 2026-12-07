---
id: boost-algo-018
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
- id: boost-algo-018-f1
  order: 1
  promptMd: 벨만-포드에서 모든 간선의 완화를 $V-1$번 반복하면 충분한 이유를 설명하세요. 한 번의 반복 안에서 간선을 보는 순서는 결과에 영향을 주나요?
  hintKo: 음수 사이클이 없을 때 최단 경로에 간선이 몇 개까지 들어갈 수 있는지 세어 보세요.
  rubricKeywords:
  - 음수 사이클이 없으면 최단 경로는 단순 경로라 간선 V-1개 이하
  - '귀납: i번째 반복 뒤 간선 i개 이하 최단 경로가 확정'
  - 간선 순서는 V-1번 뒤의 결과에는 영향 없음
  - 순서가 좋으면 더 일찍 수렴(DAG를 위상 순서로 보면 한 번)
  modelAnswerKo: '음수 사이클이 없으면 최단 경로에 사이클을 넣어도 길이가 줄지 않으므로, 같은 노드를 두 번 지나지 않는 단순 경로 중에 최단 경로가 있고 그 간선은 많아야 $V-1$개입니다. 최단 경로가 $s = v_0, v_1, \dots, v_k$일 때 $i$번째 반복에서 간선 $(v_{i-1}, v_i)$를 완화하면 $v_i$의 거리가 맞게 됩니다. 귀납적으로 $i$번 반복한 뒤에는 간선 $i$개 이하로 가는 최단 거리가 모두 구해지므로 $V-1$번이면 충분합니다.


    간선 순서는 $V-1$번 반복한 뒤의 결과에는 영향을 주지 않지만, 수렴 속도에는 영향을 줍니다. 한 반복 안에서도 앞에서 갱신한 값이 뒤의 완화에 바로 쓰이므로 순서가 좋으면 일찍 끝납니다. 예를 들어 DAG에서 간선을 위상 순서로 보면 한 번의 반복으로 끝납니다.'
  maxScore: 10
- id: boost-algo-018-f2
  order: 2
  promptMd: $V$번째 반복에서 거리가 갱신되면 음수 사이클이 있다고 판단합니다. 이 방법은 어떤 음수 사이클을 찾나요? 최단 거리가 $-\infty$인 노드를 모두 골라내려면 어떻게 하나요?
  hintKo: 시작점에서 도달할 수 없는 사이클은 어떻게 되는지, 그리고 갱신된 노드에서 갈 수 있는 노드들은 어떤 상태인지 생각해 보세요.
  rubricKeywords:
  - 시작점에서 도달 가능한 음수 사이클만 찾음
  - V번째 반복에서 갱신된 노드만으로는 −∞ 노드를 다 못 찾음
  - 갱신된 노드에서 BFS/DFS로 도달 가능한 노드를 모두 −∞로 표시
  - 전체 그래프의 사이클은 모든 거리를 0으로 시작
  modelAnswerKo: '도달할 수 없는 노드의 거리는 INF로 남아 완화되지 않으므로, 이 방법은 시작점에서 도달할 수 있는 음수 사이클만 찾습니다. 그래프 어디든 음수 사이클이 있는지 보려면 모든 노드의 거리를 0으로 놓고 시작합니다.


    $V$번째 반복에서 갱신된 노드는 음수 사이클 위에 있거나 음수 사이클에서 도달할 수 있는 노드입니다. 하지만 그 반복 한 번에 갱신된 노드가 $-\infty$인 노드 전부는 아닙니다. 그래서 $V$번째 반복에서 갱신된 노드들을 모두 출발점으로 BFS나 DFS를 해서 도달할 수 있는 노드를 모두 $-\infty$로 표시합니다. 같은 효과로 $V-1$번 더 반복하면서 갱신되는 노드를 $-\infty$로 전파해도 됩니다.'
  maxScore: 10
- id: boost-algo-018-f3
  order: 3
  promptMd: 통화 사이의 환율 그래프가 주어질 때, 여러 번 환전해서 원래 통화로 돌아오면 돈이 늘어나는 차익 거래 기회가 있는지 벨만-포드로 판단하려 합니다. 그래프를 어떻게 바꾸겠습니까?
  hintKo: 사이클을 따라 환율을 곱한 값이 1보다 큰 조건을, 더하기로 바꾸는 방법을 생각해 보세요.
  rubricKeywords:
  - 사이클의 환율 곱 > 1이 차익 조건
  - 가중치 w = −log(환율)로 바꿔 곱을 합으로
  - 곱 > 1 ⇔ 가중치 합 < 0, 즉 음수 사이클
  - 모든 거리를 0으로 시작해 전체에서 탐색
  - 부동소수 오차에 작은 허용치(epsilon)
  modelAnswerKo: '사이클을 따라 환율 $r_1 r_2 \cdots r_k$의 곱이 1보다 크면 차익 거래가 가능합니다. 로그를 취하면 곱이 합이 되므로 간선 가중치를 $w = -\log r$로 둡니다. 그러면 $\prod r_i > 1 \iff \sum \log r_i > 0 \iff \sum w_i < 0$이라, 차익 거래 기회는 정확히 음수 사이클입니다.


    어느 통화에서 시작하든 찾아야 하므로 모든 노드의 거리를 0으로 놓고 벨만-포드를 돌린 뒤, $V$번째 반복에서 갱신이 있는지 봅니다. 로그와 부동소수 계산에는 오차가 있으므로 갱신 조건에 아주 작은 허용치를 둬서, 오차 때문에 생긴 가짜 음수 사이클을 걸러야 합니다. 이전 노드를 기록해 두면 사이클을 거슬러 올라가 실제 환전 순서도 얻을 수 있습니다.'
  maxScore: 10
---

## 문제

벨만-포드 알고리즘은 어떻게 동작하나요? 모든 간선의 완화를 $V-1$번 반복하는 이유와 음수 사이클을 찾는 방법, 시간 복잡도를 설명하세요.

## 해설

다익스트라 알고리즘은 한 번 꺼낸 노드의 거리를 확정하므로, 음수 간선이 있으면 나중에 나타나는 더 짧은 경로를 반영하지 못해 틀린 답을 낼 수 있다. 음수 사이클이 있으면 최단 거리 자체가 정의되지 않는다. 벨만 포드 알고리즘을 사용하면 음수 사이클을 찾을 수 있다.

기본적인 개념은 **모든 엣지**를 거치면서 최단거리를 찾는 것이다. 이 작업을 모든 노드에 대해 진행한다. 시간 복잡도는 $O(VE)$($V$: 노드 개수, $E$: 엣지 개수) 이다.

1. 출발 노드를 설정한다.
2. 최단 거리 테이블을 출발 노드는 0 나머지는 INF 로 초기화한다.
3. 모든 $E$를 확인하며 테이블 값보다 (현재 노드 최단거리 + 현재노드에서 해당 노드로 가는 거리)가 작다면 테이블을 갱신하는 것을 $V-1$번 반복한다.

이후 음수 사이클을 확인하기 위해서는 3의 과정을 한 번만 더 수행한다. 이 때, 테이블이 갱신된다면 음수 사이클이 있는 것이다.

벨만 포드 알고리즘은 모든 간선을 노드 개수만큼 반복하므로 다익스트라보다 느리다. 하지만 음수 간선이 있어도 최단 거리를 구하고, 음수 사이클이 있으면 그것을 검출할 수 있다는 점이 특징이다.

```python
import sys
input = sys.stdin.readline
INF = int(1e9)

def bf(start):
  dist[start] = 0
  for i in range(n):
    for j in range(m):
      cur = edges[j][0]
      next_node = edges[j][1]
      cost = edges[j][2]
      if dist[cur] != INF and dist[next_node] > dist[cur] + cost:
        dist[next_node] = dist[cur] + cost
        if i == n - 1:
          return True
  return False

n, m = map(int, input().split())
edges = []
dist = [INF] * (n+1)

for _ in range(m):
  a, b, c = map(int, input().split())
  edges.append((a, b, c))

start = 1
negative_cycle = bf(start)

if negative_cycle:
  print("negative cycle")
else:
  for i in range(2, n+1):
    if dist[i] == INF:
      print("INF")
    else:
      print(dist[i])
```

**References**
- [[Python] 최단 경로 - 벨만 포드(Bellman-Ford) 알고리즘 구현하기 - younge.log](https://velog.io/@younge/Python-%EC%B5%9C%EB%8B%A8-%EA%B2%BD%EB%A1%9C-%EB%B2%A8%EB%A7%8C-%ED%8F%AC%EB%93%9CBellman-Ford-%EC%95%8C%EA%B3%A0%EB%A6%AC%EC%A6%98)
- [[알고리즘] 벨만-포드 알고리즘(Bellman-Ford Algorithm) - 딥러닝 공부방](https://deep-learning-study.tistory.com/587)

---

_검수에서 원문의 오류를 바로잡았다. 원문은 위 출처에 있다._

---

### 보강

_아래는 검수에서 덧붙인 내용이며 원문에 없다._

- **$V-1$번이면 충분한 이유**: 음수 사이클이 없으면 최단 경로는 같은 노드를 두 번 지나지 않으므로 간선이 많아야 $V-1$개다. $i$번째 반복이 끝나면 간선 $i$개 이하로 가는 최단 거리가 모두 구해져 있다(귀납).
- **찾는 음수 사이클의 범위**: 위 코드는 `dist[cur] != INF`인 간선만 완화하므로 시작점에서 도달할 수 있는 음수 사이클만 찾는다. 그래프 전체에서 찾으려면 모든 노드의 거리를 0으로 놓고 시작한다(모든 노드로 가는 가중치 0의 간선을 가진 가상의 시작점과 같다).
- **조기 종료**: 한 번의 반복에서 아무것도 갱신되지 않으면 그 뒤로도 바뀌지 않으므로 멈춰도 된다.
- 위 코드의 `sys.input`과 `edges.append(a, b, c)`는 원문에서 실행되지 않던 부분이라 고쳤다.

---

_문제 문장은 검수에서 면접 질문으로 고쳐 썼다. 원문 제목: 「Bellman-Ford」_
