import { defineConfig, devices } from "@playwright/test";

/**
 * UI 테스트 (PLAN M3/M4 완료 기준: 타임스탬프 이동, 375·1440px 가로 스크롤 없음, 출처 배지 DOM 검사 + 리뷰 회귀).
 * 데모 로그인 흐름이 있어 `npm run build:e2e`(NEXT_PUBLIC_DEMO_AUTH=1)로 빌드한 뒤 실행한다: `npm run test:e2e`.
 * YouTube 요청은 테스트마다 막는다 (네트워크·재생에 기대지 않는다).
 */
const PORT = 3100;

export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  use: { baseURL: `http://127.0.0.1:${PORT}`, trace: "retain-on-failure" },
  projects: [
    { name: "chromium", use: { ...devices["Desktop Chrome"] }, testIgnore: /mock-interview\.spec\.ts/ },
    // 모의면접 점수는 FSRS 평점으로도 저장된다(API 모드). 복습 테스트의 전후 숫자를 흔들지 않게 다른 테스트가 끝난 뒤에 돈다.
    { name: "mock-interview", use: { ...devices["Desktop Chrome"] }, testMatch: /mock-interview\.spec\.ts/, dependencies: ["chromium"] },
    // AI 면접관·발표 연습 모바일 뷰포트 (docs/AI_INTERVIEWER.md §7). CI 는 chromium 만 설치하므로 Pixel 7.
    // 서버 AI 동시 호출 상한(1 + 대기 1)에 걸리지 않게 데스크톱 뒤에 돈다.
    { name: "mobile", use: { ...devices["Pixel 7"] }, testMatch: /ai-(interviewer|presentation)\.spec\.ts/, dependencies: ["chromium"] },
  ],
  webServer: {
    command: `npx next start -p ${PORT} -H 127.0.0.1`,
    url: `http://127.0.0.1:${PORT}/roles/agent`,
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
});
