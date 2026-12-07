---
id: eip-db-c032
topicId: eip-w-db-physical
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 2.4.1.4
reviewTarget:
  cardId: eip-db-c033
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

데이터베이스 암호화 방식(API·플러그인·TDE)과 대칭·비대칭·해시는 어떻게 쓰는가?

## 해설

**DB 암호화 방식**

| 방식 | 위치 | 특징 |
|---|---|---|
| **API 방식** | 응용 프로그램이 암호화 라이브러리를 호출 | DB 부하가 적다. 응용을 고쳐야 한다 |
| **플러그인(DB 함수) 방식** | DB 서버에 설치한 암호화 모듈(함수·뷰·트리거) | 응용 수정이 적다. DB 서버 부하가 늘어난다 |
| **TDE** (투명한 데이터 암호화) | DBMS 커널이 저장 시 자동 암호화 | 응용·SQL 수정이 없다. DBMS 가 지원해야 한다 |
| 파일(OS) 암호화 | OS·스토리지가 파일 단위로 암호화 | 적용이 쉽다. 세밀한 제어가 어렵다 |

**알고리즘 선택**
- 열 값 암호화: **대칭키**(AES, ARIA, SEED). 빠르다.
- 키 교환·서명: **비대칭키**(RSA, ECC).
- **비밀번호**: 복호화할 필요가 없으므로 **일방향 해시**로 저장한다. 사용자마다 다른 **솔트**를 쓰고, SHA-256 같은 빠른 범용 해시 한 번이 아니라 bcrypt·scrypt·Argon2·PBKDF2 처럼 **일부러 느린 비밀번호 전용 함수**를 쓴다(유출 후 대입 공격 비용을 높인다).
- 키는 데이터와 분리해 키 관리 시스템(KMS·HSM)에 보관한다.
