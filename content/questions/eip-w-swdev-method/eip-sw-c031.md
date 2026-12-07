---
id: eip-sw-c031
topicId: eip-w-swdev-method
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.5.1.3
reviewTarget:
  cardId: eip-sw-c032
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

요구공학 방법론(요구사항 개발과 관리 절차)은 어떻게 적용하는가?

## 해설

**요구공학 방법론**은 개발 방법론 안에서 요구사항을 다루는 절차를 정한 것이다.

1. **도출**: 이해관계자 식별 → 인터뷰·워크숍·관찰·설문·브레인스토밍·프로토타이핑·유스케이스로 요구 수집.
2. **분석**: 분류(기능·비기능), 충돌 해결·우선순위 결정(MoSCoW: Must·Should·Could·Won't), 개념 모델 작성(DFD·UML).
3. **명세**: 요구사항 명세서(SRS) 작성. 구성은 ISO/IEC/IEEE 29148 을 참고한다(구판 교재의 IEEE 830 은 이것으로 대체된 종전 권고안). 정형·비정형 명세.
4. **확인 및 검증**: 검토(동료 검토·워크스루·인스펙션), 프로토타입 확인, 추적성 점검.
5. **관리**: 기준선 설정, 변경 통제(CCB), 추적 매트릭스 유지.

**요구사항 확인(Validation)** 은 명세가 이해관계자의 실제 필요를 반영하는지, **요구사항 검증(Verification)** 은 명세가 완전성·일관성 등 정해진 작성 기준을 지키는지 본다. 제품 단계의 V&V 로 넓히면 검증은 "제품을 올바르게 만들고 있는가(명세대로)", 확인은 "올바른 제품을 만들고 있는가(사용자 요구대로)"로 요약한다.
