---
id: eip-ism-c007
topicId: eip-w-ism-itpm
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.4.1
reviewTarget:
  cardId: eip-ism-c008
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터베이스 신기술 용어(빅데이터, NoSQL, 하둡, 데이터 웨어하우스·마트·레이크, 데이터 마이닝)는 무엇인가?

## 해설

- **빅데이터의 특성(3V)**: Volume(규모), Velocity(속도), Variety(다양성). Veracity(정확성)·Value(가치)를 더해 5V 로도 쓴다.
- **NoSQL**: 관계형이 아닌 다양한 데이터 모델의 DB. 대개 스키마가 유연하고 수평 확장이 쉽다(정도는 제품마다 다르다). 종류는 키-값(Redis), 문서(MongoDB), 컬럼 패밀리(HBase·Cassandra), 그래프(Neo4j). 엄격한 ACID 대신 **BASE**(Basically Available, Soft state, Eventually consistent)를 택하는 경우가 많다.
- **하둡(Hadoop)**: 대용량 데이터를 여러 서버에 나눠 저장(HDFS)하고 병렬 처리(맵리듀스)하는 오픈소스 프레임워크다.
- **데이터 웨어하우스(DW)**: 여러 운영 시스템의 데이터를 의사결정용으로 통합·정제한 **주제 중심·통합·시간성·비휘발성** 저장소다.
- **데이터 마트**: 특정 부서·주제의 분석에 필요한 데이터를 모은 작은 저장소다. DW 에서 가져오면 종속형, 운영 시스템에서 직접 가져오면 독립형이다.
- **데이터 레이크**: 정형·비정형 데이터를 **원래 형태 그대로** 저장해 두고 필요할 때 가공한다.
- **데이터 마이닝**: 대량 데이터에서 숨은 규칙·패턴을 찾는다(연관 규칙, 분류, 군집).
- **OLAP**: 다차원 데이터를 대화식으로 분석한다. 연산은 롤업·드릴다운·슬라이스·다이스·피벗.
