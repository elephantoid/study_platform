---
id: eip-sw-c004
topicId: eip-w-swdev-req
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.1.2.1
reviewTarget:
  cardId: eip-sw-c005
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

요구 분석 모델링 기법(구조적 분석의 DFD·DD·소단위 명세, 객체지향 분석 방법론)은 무엇인가?

## 해설

**구조적 분석 도구**
- **자료 흐름도(DFD)**: 자료의 흐름과 변환을 그린다. 구성 요소는 **처리(Process, 원)**, **자료 흐름(Flow, 화살표)**, **자료 저장소(Data Store, 평행선)**, **단말(Terminator, 사각형)**.
- **자료 사전(DD)**: DFD 의 자료를 정의한다. 기호: `=`(정의), `+`(연결), `[ | ]`(선택), `{ }`(반복), `( )`(생략 가능), `* *`(주석).
- **소단위 명세서(Mini-Spec, 프로세스 명세서)**: 더 이상 분해하지 않는 DFD **최하위(원시) 처리** 하나의 논리를 구조적 언어·의사결정표·의사결정나무로 기술한다. 상위 처리는 하위 DFD 로 분해하므로 따로 쓰지 않는다.
- 개체 관계도(ERD), 상태 전이도(STD).

**객체지향 분석 방법론**
- **럼바우(Rumbaugh, OMT)**: **객체 모델링**(객체 다이어그램) → **동적 모델링**(상태 다이어그램) → **기능 모델링**(DFD). 순서 "객·동·기".
- **부치(Booch)**: 미시적·거시적 개발 프로세스.
- **제이콥슨(Jacobson)**: 유스케이스 중심.
- **코드와 요든(Coad-Yourdon)**: E-R 다이어그램으로 객체 행위를 모델링.
- **워프스 브록(Wirfs-Brock)**: 분석과 설계 구분 없이 고객 명세서를 평가해 설계까지 연속 수행.
