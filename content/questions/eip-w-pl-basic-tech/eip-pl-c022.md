---
id: eip-pl-c022
topicId: eip-w-pl-basic-tech
sourceId: eip-original
type: concept
difficulty: basic
roles:
- eip
examStandards:
- eip-w-2027
syllabusRefs:
- 3.3.1.5
reviewTarget:
  cardId: eip-pl-c023
status: draft
generation:
  by: claude-code
  model: claude-opus-5-5
  at: '2026-12-02'
---

## 문제

쉘 스크립트의 기본 문법(변수·조건·반복)과 자주 쓰는 리눅스 명령은 무엇인가?

## 해설

```bash
#!/bin/bash
name="eip"              # 변수 대입: = 양쪽에 공백이 없어야 한다
echo "hello $name"
if [ -f /etc/passwd ]; then echo "있음"; else echo "없음"; fi
for i in 1 2 3; do echo $i; done
n=0
while [ "$n" -lt 5 ]; do n=$((n+1)); done
case $1 in start) echo 시작;; stop) echo 종료;; esac
```

- **특수 변수**: `$0`(스크립트 이름), `$1`~`$9`(인자), `$#`(인자 개수), `"$@"`(인자를 각각 유지), `"$*"`(인자를 하나로 합침), `$?`(직전 명령의 종료 상태, 0 = 성공), `$$`(셸의 PID, 서브셸에서는 시작한 셸의 PID).
- **비교 연산자**: 숫자는 `-eq -ne -gt -lt -ge -le`, 문자열은 `= !=`, 파일은 `-f`(일반 파일) `-d`(디렉터리) `-e`(존재).

**자주 쓰는 명령**

| 명령 | 기능 |
|---|---|
| `ls`, `cd`, `pwd`, `cp`, `mv`, `rm`, `mkdir` | 파일·디렉터리 |
| `chmod 754 f` | 권한 변경(소유자 rwx=7, 그룹 r-x=5, 기타 r--=4) |
| `chown` | 소유자 변경 |
| `ps`, `kill`, `top` | 프로세스 |
| `grep`, `find`, `cat`, `head`, `tail` | 검색·내용 보기 |
| `exec 명령` | 새 프로세스를 만들지 않고 현재 셸을 그 프로그램으로 바꾼다 |

시스템 호출 `fork()` 는 자식 프로세스를 만들고, `execve()` 는 현재 프로세스의 프로그램을 바꾼다.
