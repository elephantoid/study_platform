import { test, expect, demoLogin } from "./fixtures";

/**
 * 비로그인 안내는 모드마다 다르다.
 * - 파일 모드: 복습 저장소가 없다 → "비로그인(열람 전용)" 배너(guest-auth-gate).
 * - API 모드: /review 가 로그인 없이 저장한다 → 그 배너는 거짓말이므로 저장 안내(review-live-notice)로 바꾼다.
 * 퀴즈 카드의 답안 제출 게이트는 채점 API 가 없어 두 모드 모두 그대로다 (question.spec.ts).
 */
const API_MODE = Boolean(process.env.STUDY_API_URL?.trim());
const CONCEPT = "/questions/boost-algo-004";

for (const path of ["/", "/roles/mle"]) {
  test(`대시보드 ${path}: 모드에 맞는 복습 안내를 보인다`, async ({ page }) => {
    await page.goto(path);
    if (API_MODE) {
      await expect(page.getByTestId("review-live-notice")).toContainText("로그인 불필요");
      await expect(page.getByTestId("guest-auth-gate")).toHaveCount(0);
    } else {
      await expect(page.getByTestId("guest-auth-gate")).toContainText("열람 전용");
      await expect(page.getByTestId("review-live-notice")).toHaveCount(0);
    }
  });
}

test("개념 카드: 해설을 펼친 비로그인 화면이 모드에 맞는 복습 안내를 보인다", async ({ page }) => {
  await page.goto(CONCEPT);
  await page.getByTestId("reveal-explanation-btn").click();
  const explanation = page.getByTestId("concept-explanation");
  if (API_MODE) {
    await expect(explanation.getByTestId("review-live-notice")).toBeVisible();
    await expect(explanation.getByRole("link", { name: "복습 큐" })).toHaveAttribute("href", "/review");
    await expect(page.getByTestId("guest-auth-gate")).toHaveCount(0);
  } else {
    await expect(explanation.getByTestId("guest-auth-gate")).toBeVisible();
    await expect(page.getByTestId("review-live-notice")).toHaveCount(0);
  }
});

// API 모드가 데모 로그인보다 우선한다: 문항 화면의 평가 버튼은 저장되지 않으므로 저장되는 /review 로 안내한다.
test("개념 카드: 데모 로그인이어도 API 모드면 평가 버튼 대신 저장 안내를 보인다", async ({ page }) => {
  await page.goto(CONCEPT);
  await demoLogin(page);
  await page.getByTestId("reveal-explanation-btn").click();
  const explanation = page.getByTestId("concept-explanation");
  if (API_MODE) {
    await expect(explanation.getByTestId("review-live-notice")).toBeVisible();
    await expect(explanation.getByTestId("fsrs-rate-3")).toHaveCount(0);
  } else {
    await expect(explanation.getByTestId("fsrs-rate-3")).toBeVisible();
    await expect(page.getByTestId("review-live-notice")).toHaveCount(0);
  }
  await expect(page.getByTestId("guest-auth-gate")).toHaveCount(0);
});
