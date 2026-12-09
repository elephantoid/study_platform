import { test, expect, demoLogin } from "./fixtures";

/**
 * 비로그인 안내는 모드마다 다르다.
 * - 파일 모드: 복습 저장소가 없다 → "비로그인(열람 전용)" 배너(guest-auth-gate).
 * - API 모드: /review 가 로그인 없이 저장한다 → 그 배너는 거짓말이므로 저장 안내(review-live-notice)로 바꾼다.
 * 문항 화면의 평가는 API 모드면 그 자리에서 저장한다(ReviewRating). 퀴즈 카드 답안 제출은 로그인이 없다 (question.spec.ts).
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

test("개념 카드: 해설을 펼친 비로그인 화면이 모드에 맞는 평가·안내를 보인다", async ({ page }) => {
  await page.goto(CONCEPT);
  await page.getByTestId("reveal-explanation-btn").click();
  const explanation = page.getByTestId("concept-explanation");
  if (API_MODE) {
    await expect(explanation.getByTestId("fsrs-rate-3")).toBeEnabled();
    await expect(page.getByTestId("guest-auth-gate")).toHaveCount(0);
  } else {
    await expect(explanation.getByTestId("guest-auth-gate")).toBeVisible();
    await expect(page.getByTestId("review-live-notice")).toHaveCount(0);
  }
});

// API 모드는 그 자리에서 저장하는 평가를 보인다(저장 자체는 review.spec 이 본다: 병렬 테스트끼리 오늘 평가 수가 섞이지 않게
// 여기서는 누르지 않는다). 파일 모드는 데모 로그인 뒤 저장되지 않는 평가만 보인다.
test("개념 카드: API 모드면 저장되는 평가, 파일 모드면 데모 로그인 뒤 저장 안 되는 평가가 보인다", async ({ page }) => {
  await page.goto(CONCEPT);
  await demoLogin(page);
  await page.getByTestId("reveal-explanation-btn").click();
  const explanation = page.getByTestId("concept-explanation");
  if (API_MODE) {
    await expect(explanation.getByTestId("fsrs-rate-3")).toBeEnabled();
    await expect(explanation.getByTestId("review-live-notice")).toHaveCount(0);
  } else {
    await expect(explanation.getByTestId("fsrs-rate-3")).toBeVisible();
    await expect(page.getByTestId("review-live-notice")).toHaveCount(0);
  }
  await expect(page.getByTestId("guest-auth-gate")).toHaveCount(0);
});
