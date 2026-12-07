---
id: eip-pl-c013
topicId: eip-w-pl-lang
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.2.2.4
reviewTarget:
  cardId: eip-pl-c014
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

선언형 프로그래밍 언어(함수형·논리형·마크업)는 무엇이며 명령형과 어떻게 다른가?

## 해설

**명령형(절차적·객체지향)** 은 **어떻게(How)** 할지 절차를 적는다. **선언형**은 **무엇을(What)** 원하는지만 적고 처리 방법은 시스템에 맡긴다.

| 분류 | 특징 | 대표 언어 |
|---|---|---|
| **함수형** | 함수를 값처럼 다루고, 상태 변경과 부수 효과를 피한다(순수 함수, 불변 데이터, 재귀) | LISP, Haskell, Scheme, Erlang |
| **논리형** | 사실과 규칙을 선언하고 질의하면 추론으로 답을 찾는다 | **Prolog** |
| **질의 언어** | 원하는 결과 조건만 적는다 | SQL |
| **마크업** | 문서 구조를 태그로 기술한다 | HTML, XML |

SQL 의 `SELECT … WHERE` 는 결과 조건만 적고 실행 순서(인덱스·조인 방법)는 옵티마이저가 정한다. 선언형의 대표 예다.
