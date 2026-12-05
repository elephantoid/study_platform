---
id: eip-pl-c029
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.3.3
reviewTarget:
  cardId: eip-pl-c018
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

패키지와 패키지 관리자(apt·yum·pip·npm·Maven), 시맨틱 버전은 무엇인가?

## 해설

**패키지**는 프로그램과 그 실행에 필요한 파일·메타데이터(이름, 버전, 의존성)를 하나로 묶은 배포 단위다. **패키지 관리자**는 설치·업데이트·삭제를 한다. APT·YUM·DNF 는 저장소에서 의존 패키지까지 찾아 설치하고, `dpkg`·`rpm` 은 로컬 패키지를 처리하며 의존성을 검사만 한다.

| 관리자 | 대상 | 예 |
|---|---|---|
| apt / dpkg | Debian·Ubuntu 리눅스 (.deb) | `apt install nginx` |
| yum / dnf / rpm | Red Hat·CentOS 리눅스 (.rpm) | `yum install httpd` |
| pip | Python 패키지 | `pip install requests` |
| npm / yarn | JavaScript(Node.js) 패키지 | `npm install express` |
| Maven / Gradle | Java 라이브러리 | pom.xml / build.gradle 에 의존성 선언 |

**시맨틱 버전(SemVer)** `주.부.수(MAJOR.MINOR.PATCH)`: 1.0.0 이후 공개 API 에서 호환되지 않는 변경은 주 버전, 호환되는 기능 추가는 부 버전, 호환되는 버그 수정은 수 버전을 올린다(0.y.z 는 초기 개발 단계). 예: 2.4.1 → 2.5.0(기능 추가), 3.0.0(호환 깨짐).
잠금 파일(package-lock.json, poetry.lock)은 해석된 의존성 버전을 기록해 같은 의존성 구성을 재현한다.
