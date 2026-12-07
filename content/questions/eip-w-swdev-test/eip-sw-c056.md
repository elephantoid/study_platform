---
id: eip-sw-c056
topicId: eip-w-swdev-test
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 1.8.3.1
reviewTarget:
  cardId: eip-sw-c057
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

알고리즘의 시간 복잡도(빅오)와 정렬·탐색 알고리즘의 복잡도는 어떻게 되는가?

## 해설

**빅오(Big-O) 표기**: 입력 크기 n 이 커질 때 실행 시간의 상한을 나타낸다.
O(1) < O(log n) < O(n) < O(n log n) < O(n²) < O(2ⁿ) < O(n!)

| 알고리즘 | 평균 | 최악 | 비고 |
|---|---|---|---|
| 선택·버블·삽입 정렬 | O(n²) | O(n²) | 삽입 정렬은 이미 정렬된 입력에서 O(n). 일반적으로 역전 쌍 수 I 에 대해 O(n + I) 라서 I 가 O(n) 이면 선형 시간 |
| **퀵 정렬** | O(n log n) | **O(n²)** | 피벗 선택이 나쁘면 최악 |
| **힙 정렬** | O(n log n) | O(n log n) | |
| **병합 정렬** | O(n log n) | O(n log n) | 추가 메모리 O(n), 안정 정렬 |
| 셸 정렬 | 간격 수열에 따라 다름(수험서는 약 O(n^1.5)) | 수열에 따라 다름(n/2 부터 절반씩 줄이면 O(n²)) | 삽입 정렬 개선 |
| 기수 정렬 | O(dn) | O(dn) | 자릿수 d |
| 순차 탐색 | O(n) | O(n) | |
| **이진 탐색** | O(log n) | O(log n) | **정렬된** 데이터가 필요 |
| 해시 탐색 | O(1) | O(n) | 충돌이 몰리면 느려진다 |

**설계 기법**: 분할 정복(병합·퀵 정렬), 동적 계획법(부분 문제 결과 저장), 탐욕법(그때그때 최선), 백트래킹(되돌아가며 탐색).
