---
id: eip-ism-c006
topicId: eip-w-ism-itpm
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.3.2
reviewTarget:
  cardId: eip-ism-c007
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

서버장비 운영 용어(Secure OS, RAID, 고가용성 HA, DAS·NAS·SAN)는 무엇인가?

## 해설

- **Secure OS**: 운영체제 커널에 보안 기능(강제적 접근통제, 식별·인증, 감사)을 넣어 해킹으로부터 시스템을 보호하는 운영체제다. 강제적 접근통제가 관리자 프로세스에도 적용되면 관리자 권한을 얻어도 정책 밖 행동을 막을 수 있다.
- **RAID**: 여러 디스크를 묶어 성능이나 안정성을 높인다.

  | 레벨 | 방식 | 특징 |
  |---|---|---|
  | RAID 0 | 스트라이핑 | 병렬 입출력으로 빠르지만 중복 저장이 없어 디스크 하나만 고장 나도 데이터를 잃는다 |
  | RAID 1 | 미러링 | 같은 데이터를 두 디스크에 쓴다. 용량 효율 50% |
  | RAID 5 | 스트라이핑 + 분산 패리티 | 디스크 하나 고장까지 복구. 최소 3개 |
  | RAID 6 | 이중 분산 패리티 | 디스크 두 개 고장까지 복구. 최소 4개 |

- **고가용성(HA)**: 장애가 나도 서비스 중단을 최소화하도록 이중화한다. Active-Standby 는 대기 서버가 장애를 감지(하트비트)해 넘겨받고(**페일오버**), Active-Active 는 남은 노드가 부하를 이어받는다. 가용률 99.999%("파이브 나인")는 연간 약 5분 정지를 뜻한다.
- **스토리지 연결**: DAS(서버에 직접 연결), NAS(LAN 위 파일 공유), SAN(전용망 블록 공유).
