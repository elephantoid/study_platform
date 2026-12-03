---
id: eip-db-c029
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.1
reviewTarget:
  cardId: eip-db-c030
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

DB 스토리지 구성 방식 DAS·NAS·SAN 은 어떻게 다른가?

## 해설

| 방식 | 연결 | 접근 단위 | 특징 |
|---|---|---|---|
| **DAS** (Direct Attached Storage) | 서버에 직접 연결(SAS 등) | 블록 | 단순하고 빠르다. 다른 서버와 공유하기 어렵고 확장성이 낮다 |
| **NAS** (Network Attached Storage) | 일반 LAN(이더넷) | **파일**(NFS·SMB) | 여러 서버가 파일을 공유하기 쉽다. 네트워크 부하와 파일 서버 처리 오버헤드가 있다 |
| **SAN** (Storage Area Network) | 전용 고속망(파이버 채널). IP 망을 쓰는 iSCSI 방식(IP-SAN)도 있다 | **블록** | 여러 서버가 블록 스토리지를 공유하며 높은 성능을 낸다(실제 성능은 망·장비 구성에 따라 다르다). 비용이 높다 |

DB 처럼 랜덤 블록 I/O 가 많고 고가용성 클러스터(여러 서버가 같은 디스크를 봄)가 필요하면 SAN 을 주로 쓴다. 용량 산정 시 데이터·인덱스·로그·백업·임시 공간과 증가율을 함께 본다.
