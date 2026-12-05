---
id: eip-pl-c021
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.4
reviewTarget:
  cardId: eip-pl-c022
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

환경 변수는 무엇이며 운영체제별로 어떻게 확인·설정하는가?

## 해설

**환경 변수**는 운영체제와 프로세스가 참조하는 **이름 = 값** 형태의 설정이다. 실행 파일을 찾을 경로, 사용자 정보, 언어 설정 등을 담는다. 자식 프로세스는 부모의 환경 변수를 물려받는다.

| 작업 | 유닉스·리눅스 | 윈도우 |
|---|---|---|
| 전체 보기 | `env`, `printenv` (`set` 은 셸 변수까지 보인다) | `set` |
| 값 보기 | `echo $HOME` | `echo %USERPROFILE%` |
| 설정 | `export JAVA_HOME=/opt/jdk` | `set JAVA_HOME=C:\jdk` (영구: 시스템 속성·`setx`) |

**주요 환경 변수**
- `PATH`: 명령을 찾을 디렉터리 목록(유닉스 구분자 `:`, 윈도우 `;`)
- `HOME` / `USERPROFILE`: 사용자 홈 디렉터리
- `USER`, `SHELL`, `LANG`, `PWD`(현재 디렉터리)
- `JAVA_HOME`, `CLASSPATH`: 자바 설치·클래스 경로

내보내기(export) 속성이 없는 셸 변수는 자식 프로세스에 전달되지 않는다. PATH 처럼 이미 내보낸 변수는 값을 바꿔도 계속 전달된다.
