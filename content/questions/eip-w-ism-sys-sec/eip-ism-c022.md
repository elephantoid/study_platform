---
id: eip-ism-c022
topicId: eip-w-ism-sys-sec
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.3.1.4
reviewTarget:
  cardId: eip-ism-c023
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

보안 아키텍처는 무엇이며, 보안의 3요소와 심층 방어·제로 트러스트는 무엇인가?

## 해설

**보안 아키텍처**는 보안 요구사항을 만족하도록 시스템의 보안 구성 요소(인증, 접근통제, 암호화, 감사, 네트워크 분리 등)와 그 관계를 설계한 구조다. 관리적·물리적·기술적 보호 대책을 함께 다룬다.

- **정보보안 3요소(CIA)**: **기밀성**(Confidentiality, 인가된 사람만 본다), **무결성**(Integrity, 권한 없이 변경·삭제되지 않는다), **가용성**(Availability, 필요할 때 쓸 수 있다). 여기에 인증, 부인 방지를 더하기도 한다.
- **심층 방어(Defense in Depth)**: 한 겹이 뚫려도 다음 겹이 막도록 여러 보안 계층(방화벽 → IPS → 서버 보안 → 응용 보안 → 데이터 암호화)을 겹쳐 둔다.
- **제로 트러스트**: "내부망이라서 믿는다"를 버리고, 자원에 접근을 허용하기 전에 사용자와 기기 상태를 평가하며 허용 뒤에도 계속 점검한다("절대 신뢰하지 말고 항상 검증하라").
- **DMZ**: 외부에 공개하는 서버(웹·메일)를 내부망과 분리한 중간 구역에 둔다.
- **최소 권한 원칙**, **직무 분리**도 아키텍처 설계 원칙이다.
