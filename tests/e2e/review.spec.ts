import { test, expect, demoLogin } from "./fixtures";

/**
 * /review 는 두 모드로 돈다 (docs/API.md §4.4).
 * - 파일 모드(STUDY_API_URL 없음, CI `ui`): 저장하지 않는 데모 큐.
 * - API 모드(CI `parity`: Rust 서버 + SQLite): 실제 FSRS 큐. 평가가 저장되고 새로고침해도 남는다.
 * 평가를 쓰는 테스트가 서로 숫자를 흔들지 않게 이 파일은 순서대로 돈다.
 */
const API_MODE = Boolean(process.env.STUDY_API_URL?.trim());

test.describe.configure({ mode: "serial" });

test.describe("파일 모드", () => {
  test.skip(API_MODE, "STUDY_API_URL 이 있으면 API 모드 테스트가 대신한다");

  test("비로그인은 빈 큐 안내를 보고 크래시하지 않는다", async ({ page }) => {
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto("/review");
    await expect(page.getByTestId("review-empty-state")).toBeVisible();
    await expect(page.getByTestId("review-file-mode-notice")).toContainText("저장되지 않는 데모");
    expect(errors).toEqual([]);
  });

  test("정답은 기본으로 숨기고, 펼치기 전에는 평점을 고를 수 없고, 카드를 바꾸면 다시 숨긴다", async ({ page }) => {
    await page.goto("/review");
    await demoLogin(page);
    await expect(page.getByTestId("review-card")).toBeVisible();
    await expect(page.getByTestId("review-answer")).toHaveCount(0);
    await expect(page.getByTestId("fsrs-rate-3")).toBeDisabled();

    await page.getByTestId("toggle-answer-btn").click();
    await expect(page.getByTestId("review-answer")).toBeVisible();
    await page.getByTestId("fsrs-rate-3").click();
    await expect(page.getByTestId("fsrs-rating-recorded")).toBeVisible();
    await expect(page.getByTestId("fsrs-rating-recorded")).toContainText("저장되지 않습니다");
    await expect(page.getByTestId("fsrs-self-rating")).not.toContainText(/\+\d+일/);

    await page.getByRole("button", { name: "다음 복습 카드 →" }).click();
    await expect(page.getByTestId("review-answer")).toHaveCount(0);
    await expect(page.getByTestId("fsrs-rate-3")).toBeDisabled();
  });

  test("저장하지 않는 데모라 서버 현황 숫자를 보이지 않는다 (평가 뒤 낡은 숫자가 남을 곳이 없다)", async ({ page }) => {
    await page.goto("/review");
    await demoLogin(page);
    await page.getByTestId("toggle-answer-btn").click();
    await page.getByTestId("fsrs-rate-1").click();
    await expect(page.getByTestId("fsrs-rating-recorded")).toBeVisible();
    await expect(page.getByTestId("review-stats")).toHaveCount(0);
  });
});

test.describe("API 모드 (FSRS 저장)", () => {
  test.skip(!API_MODE, "STUDY_API_URL(Rust 서버)이 있어야 한다");

  async function reviewedToday(page: import("@playwright/test").Page): Promise<number> {
    return Number(await page.getByTestId("review-reviewed-today").innerText());
  }

  test("로그인 없이 오늘의 큐가 보이고, 정답을 펼치기 전에는 평가할 수 없다", async ({ page }) => {
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto("/review");
    await expect(page.getByTestId("review-live")).toBeVisible();
    await expect(page.getByTestId("guest-auth-gate")).toHaveCount(0);
    await expect(page.getByTestId("review-file-mode-notice")).toHaveCount(0);
    await expect(page.getByTestId("review-stats")).toBeVisible();
    await expect(page.getByTestId("review-card")).toBeVisible();
    await expect(page.getByTestId("review-answer")).toHaveCount(0);
    for (const r of [1, 2, 3, 4]) await expect(page.getByTestId(`fsrs-rate-${r}`)).toBeDisabled();
    await page.getByTestId("toggle-answer-btn").click();
    await expect(page.getByTestId("toggle-answer-btn")).toHaveAttribute("aria-expanded", "true");
    await expect(page.getByTestId("fsrs-rate-3")).toBeEnabled();
    expect(errors).toEqual([]);
  });

  test("직무 대시보드의 복습 큐 열기는 그 직무 큐로 간다 (mle)", async ({ page }) => {
    await page.goto("/roles/mle");
    await page.getByRole("link", { name: "복습 큐 열기" }).click();
    await expect(page).toHaveURL(/\/review\?role=mle/);
    await expect(page.getByTestId("review-role-scope").getByRole("link", { name: "ML Engineer" })).toHaveAttribute("aria-current", "page");
    await expect(page.locator("[data-testid=review-card][data-card-id^='eip-']")).toHaveCount(0);
  });

  test("평가하면 서버가 정한 다음 복습일이 보이고, 새로고침해도 진도가 남는다", async ({ page }) => {
    await page.goto("/review");
    const card = page.getByTestId("review-card");
    await expect(card).toBeVisible();
    const before = await reviewedToday(page);
    const ratedId = await card.getAttribute("data-card-id");
    expect(ratedId).toBeTruthy();

    await page.getByTestId("toggle-answer-btn").click();
    // Easy: 새 카드든 복습 카드든 하루 이상 뒤로 간다 → 오늘 큐에서 빠진다.
    await page.getByTestId("fsrs-rate-4").click();
    await expect(page.getByTestId("review-next-due")).toBeVisible();
    await expect(page.getByTestId("fsrs-rating-recorded")).toContainText("저장했습니다");
    await expect(page.getByTestId("fsrs-rating-recorded")).toContainText(/\d+일 뒤/);
    // 한 카드는 한 번만 평가한다 (중복 저장 방지).
    await expect(page.getByTestId("fsrs-rate-4")).toBeDisabled();
    await expect(page.getByTestId("review-reviewed-today")).toHaveText(String(before + 1));

    await page.reload();
    await expect(page.getByTestId("review-live")).toBeVisible();
    await expect(page.getByTestId("review-reviewed-today")).toHaveText(String(before + 1));
    await expect(page.locator(`[data-testid="review-card"][data-card-id="${ratedId}"]`)).toHaveCount(0);
  });

  // 회귀: 평가 직후 "지금 복습할 카드"·"오늘 나중에 다시"가 새로고침 전까지 그대로였다.
  // Again 은 새 카드든 복습 카드든 학습 단계(1·5분 뒤)로 보낸다 → 오늘 나중에 다시 +1, 지금 복습할 카드에서는 빠진다.
  test("평가하면 현황(지금 복습할 카드·오늘 나중에 다시)이 새로고침 없이 서버 값으로 바뀐다", async ({ page }) => {
    await page.goto("/review");
    const card = page.getByTestId("review-card");
    await expect(card).toBeVisible();
    const num = async (id: string) => Number(await page.getByTestId(id).innerText());
    const before = {
      due: await num("review-due-now"),
      later: await num("review-later-today"),
      newLeft: await num("review-new-left"),
      reviewed: await num("review-reviewed-today"),
    };
    const wasNew = (await card.getAttribute("data-card-state")) === "new";

    await page.getByTestId("toggle-answer-btn").click();
    await page.getByTestId("fsrs-rate-1").click();
    await expect(page.getByTestId("fsrs-rating-recorded")).toContainText("오늘 다시");

    await expect(page.getByTestId("review-later-today")).toHaveText(String(before.later + 1));
    await expect(page.getByTestId("review-reviewed-today")).toHaveText(String(before.reviewed + 1));
    await expect(page.getByTestId("review-due-now")).toHaveText(String(wasNew ? before.due : before.due - 1));
    await expect(page.getByTestId("review-new-left")).toHaveText(String(wasNew ? before.newLeft - 1 : before.newLeft));
  });

  test("375px 에서도 평가 버튼과 현황이 가로 스크롤 없이 보인다", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 800 });
    await page.goto("/review");
    await expect(page.getByTestId("review-stats")).toBeVisible();
    await page.getByTestId("toggle-answer-btn").click();
    for (const r of [1, 2, 3, 4]) {
      const box = await page.getByTestId(`fsrs-rate-${r}`).boundingBox();
      expect(box && box.x >= 0 && box.x + box.width <= 375, `fsrs-rate-${r} ${JSON.stringify(box)}`).toBe(true);
    }
    const sw = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(sw).toBeLessThanOrEqual(375);
  });
});
