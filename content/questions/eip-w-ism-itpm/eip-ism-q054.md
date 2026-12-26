---
id: eip-ism-q054
topicId: eip-w-ism-itpm
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 4.1.3.2
choices:
- SAN
- NAS
- RAID
- DAS
answerIndex: 1
reviewTarget:
  cardId: eip-ism-c006
status: draft
generation:
  by: codex
  model: gpt-6-luna
  at: '2026-12-17'
review:
  by: antigravity
  model: gemini-4-carbon
  verdict: pass
  reasons:
  - 정답 유일성·사실·해설·세세항목·지문 노출 검사 통과 (agy 직접 호출, effort high)
  at: '2026-12-17'
---

## 문제

여러 저장 장치에 파일 단위로 데이터를 저장하고 네트워크를 통해 파일 공유 서비스를 제공하는 스토리지 방식은?

## 해설

정답: ②

- ① SAN은 저장 장치에 블록 단위로 접근하는 전용 스토리지 네트워크다.
- ② 정답. NAS는 네트워크를 통해 파일 단위의 저장 공간과 공유 서비스를 제공한다.
- ③ RAID는 여러 디스크를 묶어 성능이나 가용성을 높이는 구성 방식이지, 파일 공유 스토리지 유형이 아니다.
- ④ DAS는 서버에 직접 연결하는 저장 장치다.
