import { test, expect } from "./fixtures";

/** 모의고사: 시작 → 일부 응답 → 제출 → 과목별 점수·과락·정답과 해설. seed 로 같은 시험지를 낸다. */
const URL = "/eip/mock?seed=12345";

test("시작 전에는 문항이 보이지 않고, 시작하면 120분 타이머가 돈다", async ({ page }) => {
  await page.goto(URL);
  await expect(page.getByTestId("mock-exam")).toHaveAttribute("data-phase", "ready");
  await expect(page.locator('[data-testid^="mock-q-"]')).toHaveCount(0);
  await expect(page.getByTestId("mock-timer")).toContainText("2:00:00");
  await page.getByTestId("mock-start").click();
  await expect(page.getByTestId("mock-exam")).toHaveAttribute("data-phase", "running");
  await expect(page.locator('[data-testid^="mock-q-"]').first()).toBeVisible();
  await expect(page.getByTestId("mock-timer")).toContainText(/1:59:\d\d|2:00:00/);
});

test("같은 seed 는 같은 시험지이고, 과목마다 최대 20문항이다", async ({ page }) => {
  const ids = async () => {
    await page.goto(URL);
    await page.getByTestId("mock-start").click();
    return page.locator('[data-testid^="mock-q-"]').evaluateAll((els) => els.map((e) => e.getAttribute("data-testid")));
  };
  const a = await ids();
  const b = await ids();
  expect(a).toEqual(b);
  for (const sec of await page.locator('[data-testid^="mock-subject-"]').all()) {
    expect(await sec.locator('[data-testid^="mock-q-"]').count()).toBeLessThanOrEqual(20);
  }
});

test("제출하면 채점·과목별 점수·과락 표시와 문항별 정답·해설이 나온다(제출 전에는 해설이 없다)", async ({ page }) => {
  await page.goto(URL);
  await page.getByTestId("mock-start").click();
  const qs = page.locator('[data-testid^="mock-q-"]');
  const n = await qs.count();
  expect(n).toBeGreaterThan(0);
  await expect(page.locator("main")).not.toContainText("정답: ①");
  await expect(page.locator("main details")).toHaveCount(0);

  // 첫 문항만 보기 ①을 고르고 나머지는 비워 둔다
  await qs.first().locator('input[type="radio"]').first().check();
  await expect(page.getByTestId("mock-progress")).toContainText(`1 / ${n}`);
  await page.getByTestId("mock-submit").click();
  await expect(page.getByTestId("mock-confirm")).toContainText(`${n - 1}문항을 답하지 않았습니다`);
  await page.getByTestId("mock-confirm-yes").click();

  const result = page.getByTestId("mock-result");
  await expect(result).toBeVisible();
  // 미응답이 있으면 합격/불합격을 내지 않고 미완료로 표시한다(과목별 점수·과락 표시는 참고로 남긴다)
  await expect(result).toHaveAttribute("data-status", "incomplete");
  await expect(result).toContainText("미완료");
  await expect(result).not.toContainText("불합격");
  await expect(page.locator('[data-testid^="mock-score-eip-w-"]').first()).toHaveAttribute("data-failed", "true");
  await expect(page.getByTestId("mock-reason")).toContainText(`답하지 않은 문항이 ${n - 1}개입니다`);
  await expect(qs.nth(1)).toHaveAttribute("data-correct", "false"); // 미응답은 오답
  await expect(qs.nth(1).locator("details")).toContainText("미응답");
  await expect(qs.nth(1).locator("details")).toContainText("정답:");
  await expect(page.getByTestId("mock-timer")).toContainText("종료");
});

test("대시보드에서 모의고사로 갈 수 있다", async ({ page }) => {
  await page.goto("/roles/eip");
  await page.getByTestId("eip-mock-link").click();
  await expect(page).toHaveURL(/\/eip\/mock/);
  await expect(page.getByTestId("mock-exam")).toBeVisible();
});
