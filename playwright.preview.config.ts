import { defineConfig, devices } from "@playwright/test";

/**
 * draft 미리보기 E2E: 파이프라인 강의의 교재식 읽기 화면(LectureReadingView)을 검사한다.
 * 두 파이프라인 강의가 아직 draft 라 기본 e2e 빌드에서는 읽기 화면이 렌더되지 않는다(CONTRACT §5).
 * 강의 페이지는 빌드 때 정적으로 만들어지므로 미리보기 플래그를 켠 별도 빌드(.next-preview)가 필요하다:
 *   npm run build:e2e-preview && npm run test:e2e-preview
 */
const PORT = 3101;
const ENV = "STUDY_SHOW_DRAFT=1 NEXT_DIST_DIR=.next-preview";

export default defineConfig({
  testDir: "tests/e2e-preview",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [["list"], ["html", { open: "never", outputFolder: "playwright-report-preview" }]] : "list",
  outputDir: "test-results-preview",
  use: { baseURL: `http://127.0.0.1:${PORT}`, trace: "retain-on-failure" },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: `${ENV} npx next start -p ${PORT} -H 127.0.0.1`,
    url: `http://127.0.0.1:${PORT}/lectures`,
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
});
