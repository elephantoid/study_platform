---
id: eip-sw-c041
topicId: eip-w-swdev-pkg
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.7.1.1
reviewTarget:
  cardId: eip-sw-c042
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

애플리케이션 패키징은 무엇이며 어떤 순서와 고려 사항으로 하는가?

## 해설

**애플리케이션 패키징**은 개발이 끝난 제품 소프트웨어를 **사용자에게 배포할 수 있는 형태**(설치 파일, 매뉴얼, 버전 정보)로 묶는 일이다. **사용자 중심**으로 진행한다.

**작업 순서**: 기능 식별 → 모듈화 → 빌드 진행 → 사용자 환경 분석 → 패키징 및 적용 시험 → 패키징 변경·개선 → 배포(필요하면 시험·개선을 반복).

**고려 사항**
- 사용자의 시스템 환경(운영체제, CPU, 메모리)을 정의하고 최소 사양을 정한다.
- **UI 는 시각적으로 이해하기 쉽게** 매뉴얼과 일치시킨다.
- 하드웨어·소프트웨어와 함께 관리될 수 있도록 **Managed Service** 형태로 제공하는 것이 좋다.
- 다른 여러 콘텐츠·솔루션과 **충돌 없이** 동작해야 한다.
- 고객 편의성: 설치·제거·업데이트가 쉬워야 한다.
- 버전 관리와 릴리스 노트를 함께 제공한다.
- 배포할 콘텐츠의 보안 요구를 확인하고, 필요하면 제품에 맞는 암호화와 DRM 연동을 적용한다.
