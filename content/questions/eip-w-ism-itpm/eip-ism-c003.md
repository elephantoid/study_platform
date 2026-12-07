---
id: eip-ism-c003
topicId: eip-w-ism-itpm
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.2.1
reviewTarget:
  cardId: eip-ism-c004
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

SW 개발 신기술 용어(클라우드 서비스 모델, 마이크로서비스, 서버리스, DevOps)는 각각 무엇인가?

## 해설

**클라우드 서비스 모델**

| 모델 | 제공자가 관리하는 범위 | 예 |
|---|---|---|
| **IaaS** | 서버·스토리지·네트워크 같은 인프라 | 가상 머신 임대 |
| **PaaS** | 인프라 + 운영체제·실행 환경·미들웨어(플랫폼) | 앱만 올리면 실행되는 개발 플랫폼 |
| **SaaS** | 응용 소프트웨어까지 전부 | 웹 메일, 온라인 오피스 |

- **마이크로서비스 아키텍처(MSA)**: 하나의 큰 애플리케이션을 독립적으로 배포·확장되는 작은 서비스들로 나누고 API 로 통신하게 한다. 반대말은 모놀리식 아키텍처다.
- **서버리스**: 사용자가 서버를 직접 준비·운영하지 않고 기능을 쓰는 방식이다. 그 대표 형태인 **FaaS** 는 함수 단위 코드를 올리면 이벤트가 있을 때 실행되고 사용량만큼 과금된다.
- **DevOps**: 개발과 운영을 통합해 빌드·테스트·배포를 자동화하고(CI/CD) 빠르게 반복한다.
- **컨테이너**: 애플리케이션과 라이브러리·의존성을 묶어 호환되는 환경이면 어디서나 같게 실행한다(Docker). 여러 컨테이너의 배포·확장은 오케스트레이터(Kubernetes)가 관리한다.
