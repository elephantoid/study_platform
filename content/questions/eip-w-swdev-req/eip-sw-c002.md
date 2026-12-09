---
id: eip-sw-c002
topicId: eip-w-swdev-req
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.1.1.2
reviewTarget:
  cardId: eip-sw-c003
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

UML 의 구성 요소(사물·관계·다이어그램)와 다이어그램 종류는 무엇인가?

## 해설

**UML(Unified Modeling Language)** 은 시스템을 시각적으로 모델링하는 표준 언어다(OMG 표준). 구성 요소는 **사물(Things)**, **관계(Relationships)**, **다이어그램(Diagrams)** 이다.

**사물(Things)**: 모델을 이루는 요소. 구조 사물(클래스·인터페이스·협업·유스케이스·능동 클래스·컴포넌트·노드), 행동 사물(상호작용·상태 머신), 그룹 사물(패키지), 주해 사물(주석).

**관계**

| 관계 | 의미 | 표기 |
|---|---|---|
| 연관(Association) | 서로 관련 있음 | 실선 |
| 집합(Aggregation) | 전체-부분, 부분이 **독립적으로 존재 가능** | 빈 마름모 |
| 포함(Composition) | 전체-부분, 전체가 사라지면 부분도 사라짐 | 채운 마름모 |
| 일반화(Generalization) | 상속(is-a) | 빈 삼각형 화살표 실선 |
| 의존(Dependency) | 한 요소가 다른 요소의 명세나 구현에 의존해, 그 요소가 바뀌면 영향을 받는다(매개변수로 받아 쓰는 경우 등) | 의존하는 쪽에서 대상 쪽으로 점선 화살표 |
| 실체화(Realization) | 인터페이스 구현 | 빈 삼각형 화살표 점선 |

**다이어그램**
- **구조(정적)**: 클래스, 객체, 컴포넌트, 배치(Deployment), 복합체 구조, 패키지, 프로파일.
- **행위(동적)**: 유스케이스, 시퀀스, 커뮤니케이션(협업), 상태, 활동, 상호작용 개요, 타이밍.

시퀀스 다이어그램 구성: 액터, 객체, **생명선**, 실행(활성화), 메시지. 유스케이스 관계: 연관(액터와 유스케이스를 실선으로 잇는다), 포함(`<<include>>`, 반드시 실행. 점선 화살표가 기본 → 포함 유스케이스를 향한다), 확장(`<<extend>>`, 기본 유스케이스의 지정된 확장점에 동작을 덧붙인다. 조건을 지정하면 그 조건이 충족될 때 실행. 점선 화살표가 확장 → 기본 유스케이스를 향한다), 일반화.
