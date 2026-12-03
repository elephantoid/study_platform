---
id: eip-db-q058
topicId: eip-w-db-physical
sourceId: eip-original
type: mcq
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.4
choices:
- AES 로 암호화해 키와 함께 같은 테이블에 저장한다
- 사용자마다 다른 솔트를 쓰는 느린 비밀번호 전용 해시(bcrypt·scrypt·Argon2·PBKDF2)의 결과를 저장한다
- Base64 로 인코딩해 저장한다
- 평문으로 저장하고 접근 권한만 제한한다
answerIndex: 1
reviewTarget:
  cardId: eip-db-c032
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

회원 비밀번호를 DB 에 저장하는 가장 알맞은 방법은?

## 해설

정답: ②

- ① 키가 함께 유출되면 바로 복호화된다. 비밀번호는 복호화할 필요가 없다.
- ② 정답. 일방향이라 되돌릴 수 없고, 솔트는 미리 계산한 해시표(레인보 테이블) 재사용을 막고, 느린 함수는 유출 후 대입 공격 비용을 높인다.
- ③ 인코딩은 암호화가 아니다. 누구나 되돌릴 수 있다.
- ④ 권한이 뚫리거나 백업이 유출되면 그대로 노출된다.
