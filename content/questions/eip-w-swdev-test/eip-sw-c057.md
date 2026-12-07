---
id: eip-sw-c057
topicId: eip-w-swdev-test
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.3.2
reviewTarget:
  cardId: eip-sw-c058
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

소스코드 품질 분석 도구(정적 분석·동적 분석)와 코드 품질 지표(복잡도·중복·코딩 표준)는 무엇인가?

## 해설

**소스코드 품질 분석 도구**는 코딩 표준 위반, 잠재 결함, 복잡도, 중복 코드를 찾아 품질을 높인다.

| 구분 | 방식 | 도구 |
|---|---|---|
| **정적 분석** | **실행하지 않고** 소스 코드를 분석. 코딩 규칙 위반, 잠재 결함, 보안 약점 | PMD(자바 결함), Checkstyle(코딩 표준), **SonarQube**(품질 통합 관리), Cppcheck(C/C++), ccm(복잡도) |
| **동적 분석** | **실행하면서** 메모리 누수, 스레드 결함, 성능 문제 분석 | Avalanche, **Valgrind**(메모리 누수) |

**품질 지표**
- **순환 복잡도**(McCabe): 함수 하나의 연결된 제어 흐름 그래프에서 V(G) = E − N + 2 (E 간선 수, N 노드 수). 10 이하 권장.
- 코드 중복률, 주석 비율, 함수 길이, 결합도·응집도.
- **코드 스멜**: 리팩토링이 필요한 신호(긴 메서드, 큰 클래스, 중복 코드, 긴 매개변수 목록).
- **리팩토링**: 외부 동작은 그대로 두고 내부 구조를 개선한다.
