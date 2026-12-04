# 프로젝트 범위 UI 스킬

이 폴더의 `better-*`·`interface-review` 9개는 서드파티 스킬을 **검증 후 원문 그대로** 가져온 것이다. 고치지 않는다(갱신은 아래 절차로 통째로 다시 가져온다). 프로젝트 규칙과 다른 점은 이 문서의 "프로젝트 우선 규칙"이 이긴다.

## 출처

| 스킬 | 저장소 | 커밋 (고정) | 라이선스 |
|---|---|---|---|
| better-interface, better-ui, better-accessibility, better-typography, better-layout, better-colors, better-motion, better-writing, interface-review | [jakubkrehel/skills](https://github.com/jakubkrehel/skills) | `672ae44ace6aaed65b86cbb1e2fd6fbea0e79578` | MIT, `LICENSE.jakubkrehel-skills` |

- 가져온 것: 위 9개 폴더의 마크다운. 빠진 것: 각 폴더의 `agents/openai.yaml`(Codex 전용 메타), 자율 실행형 스킬 `afk`·`upskill`(브랜치 생성·장시간 무인 커밋, 하니스 설정 읽기), 임시 페이지를 만드는 `break`·`state-machine`·`variant`·`build-design`·`explain-interface`.
- 검증(2026-12-04): 스크립트·hook·MCP 설정·외부 호출 없음(마크다운만). 숨은 유니코드·프롬프트 주입 문구 없음. `interface-review` 는 원문대로 `disable-model-invocation: true` 라 사람이 `/interface-review` 로만 부른다.

## 프로젝트 우선 규칙

1. `docs/CONTRACT.md` §5 UI 불변식이 스킬보다 우선한다. 출처(`Attribution`) 배지·`draft` 표기는 "장식"이 아니라 계약이므로 줄이거나 숨기지 않는다.
2. `app/`·`components/` 는 AG 소유다(§1). 스킬로 다듬은 변경도 AG 검수를 받는다.
3. 한국어 줄바꿈: 제목·짧은 설명에 `break-keep`(어절 단위 줄바꿈)과 `text-balance`/`text-pretty` 를 함께 쓴다. 영어 제목처럼 긴 토큰이 있는 곳은 `break-words` 를 남긴다.
4. 아직 다크 모드가 없다. 스킬의 다크 모드 지적은 다크 모드를 도입하는 PR 에서만 다룬다.
5. 검증 기준: 대비 4.5:1, 375·1440px 가로 스크롤 없음(`tests/e2e/layout.spec.ts`), `npm run test:e2e` 통과.

## 설치하지 않고 안내만 하는 스킬

**UI/UX Pro Max** ([nextlevelbuilder/ui-ux-pro-max-skill](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill), MIT, 검증 커밋 `16ee3db4d23d249c57e95f25f0517ab1d80ffd1d`). 핵심 스킬(`.claude/skills/ui-ux-pro-max/`)은 표준 라이브러리 Python 으로 로컬 CSV 를 검색할 뿐 네트워크를 쓰지 않는다. 다만 3.8MB 데이터라 레포에 넣지 않는다. 필요할 때 레포 밖에 받아 쓴다:

```bash
git clone https://github.com/nextlevelbuilder/ui-ux-pro-max-skill ~/src/ui-ux-pro-max-skill
git -C ~/src/ui-ux-pro-max-skill checkout 16ee3db4d23d249c57e95f25f0517ab1d80ffd1d
python3 ~/src/ui-ux-pro-max-skill/.claude/skills/ui-ux-pro-max/scripts/search.py "dashboard accessibility" --stack nextjs
```

같은 저장소의 `stack/.claude/settings.json`(`enableAllProjectMcpServers`, `Read(//home/**)`)·`stack/.mcp.json`(`npx …@latest` 고정 안 된 MCP 3개)과 `design`·`brand` 스킬(외부 이미지 생성 API 키 사용)은 가져오지 않는다.

## 갱신 절차

1. 새 커밋을 받아 `git diff <고정 SHA>..<새 SHA> -- skills/` 를 전부 읽는다(스크립트·hook·외부 URL 추가 여부).
2. 9개 폴더를 통째로 바꾸고 이 표의 SHA 를 고친다.
