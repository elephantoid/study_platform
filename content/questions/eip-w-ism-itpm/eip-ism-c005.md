---
id: eip-ism-c005
topicId: eip-w-ism-itpm
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.3.1
reviewTarget:
  cardId: eip-ism-c006
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서버·인프라 신기술(가상화, 하이퍼바이저, 컨테이너, 엣지 컴퓨팅, HCI)은 무엇인가?

## 해설

- **서버 가상화**: 한 대의 물리 서버에서 여러 가상 머신(VM)을 독립적으로 실행해 자원 활용률을 높인다.
- **하이퍼바이저**: VM 을 만들고 관리하는 소프트웨어다.
  - **Type 1(네이티브·베어메탈)**: 하드웨어 위에서 바로 동작한다. 성능이 좋다(Xen, VMware ESXi, KVM).
  - **Type 2(호스트형)**: 호스트 운영체제 위에서 응용처럼 동작한다(VirtualBox 등).
- **컨테이너**: VM 처럼 운영체제 전체를 띄우지 않고 **호스트 커널을 공유**하며 프로세스 단위로 격리한다. 가볍고 빨리 뜬다.
- **엣지 컴퓨팅**: 데이터를 중앙 클라우드까지 보내지 않고 **발생 지점 가까이**에서 처리해 지연을 줄인다. 포그 컴퓨팅도 비슷한 개념이다.
- **HCI(하이퍼 컨버지드 인프라)**: 서버·스토리지·네트워크를 하나의 소프트웨어 정의 장비로 통합해 노드를 추가하는 방식으로 확장한다.
