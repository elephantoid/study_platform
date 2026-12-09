---
id: eip-sw-c005
topicId: eip-w-swdev-req
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.1.2.2
reviewTarget:
  cardId: eip-sw-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

분석 자동화 도구(CASE)는 무엇이며 상위·하위·통합 CASE 는 어떻게 나뉘는가?

## 해설

**CASE(Computer Aided Software Engineering)** 는 요구 분석·설계·구현·테스트 같은 소프트웨어 개발 과정을 자동화·지원하는 도구다.

| 구분 | 지원 단계 | 예 |
|---|---|---|
| **상위 CASE** | 생명주기 앞부분: 요구 분석, 설계(모델링, 명세 작성, 일관성 검사) | DFD·UML 작성 도구 |
| **하위 CASE** | 생명주기 뒷부분: 코드 생성, 테스트, 문서화 | 코드 생성기, 테스트 도구 |
| **통합 CASE** | 전 과정 통합 지원 | |

- **장점**: 개발 기간 단축, 표준화된 산출물, 문서화 자동, 유지보수 용이, 품질 향상.
- **주요 기능**: 다이어그램 작성, 자료 사전 관리, 명세의 일관성·완전성 검사, 코드 자동 생성, 산출물 간 추적.
- 대표 도구: SADT(구조적 분석 설계 기법, SoftTech 사, 블록 다이어그램), SREM(TRW 사, 실시간 처리 시스템용, RSL·REVS 사용), PSL/PSA(미시간 대학, 문제 기술 언어·분석기), TAGS(시스템 공학 방법 전 과정 자동화, IORL 사용).
