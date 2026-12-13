import { test, expect } from "../e2e/fixtures";

// STUDY_SHOW_DRAFT=1 빌드에서만 돈다(playwright.preview.config.ts). 파이프라인 강의 두 개.
const LECTURES = ["/lectures/cs329z-2026au-l01", "/lectures/cme295-2025au-l01"];

const toSec = (t: string) => t.trim().split(":").map(Number).reduce((a, n) => a * 60 + n, 0);

for (const path of LECTURES) {
  test(`읽기 본문이 렌더되고 카드형은 없다 ${path}`, async ({ page }) => {
    await page.goto(path);
    await expect(page.getByTestId("lecture-reading-view")).toBeVisible();
    await expect(page.getByTestId("slide-by-slide-reader")).toHaveCount(0);
    expect(await page.locator('[data-testid^="reading-section-"]').count()).toBeGreaterThan(5);
    // 본문 문장마다 근거 시각 버튼이 하나씩 있다. 문장 수는 재초안·재판정마다 바뀌므로(12-10 CS329Z L01 은 39) 하한만 본다.
    expect(await page.locator('[data-testid^="evidence-"]').count()).toBeGreaterThan(30);
    await expect(page.getByTestId("pipeline-provenance-note")).toBeVisible();
    await expect(page.getByRole("navigation", { name: "강의 목차" }).first()).toBeAttached();
  });

  test(`근거 시각을 누르면 영상이 그 초로 가고 문장이 강조된다 ${path}`, async ({ page }) => {
    await page.goto(path);
    const player = page.getByTestId("youtube-player");
    const iframe = page.getByTestId("youtube-embed-iframe");
    await expect(iframe).toHaveCount(0); // 누르기 전에는 파사드만 있다
    const buttons = page.locator('[data-testid^="evidence-"]');
    let srcFirst: string | null = null;
    for (const i of [0, 7]) {
      const b = buttons.nth(i);
      const sec = toSec((await b.textContent()) ?? "");
      await b.click();
      await expect(player).toHaveAttribute("data-current-sec", String(sec));
      await expect(b.locator("xpath=preceding-sibling::span[1]")).toHaveClass(/bg-amber-100/);
      if (srcFirst === null) {
        await expect(iframe).toHaveAttribute("src", new RegExp(`start=${sec}&autoplay=1`)); // 첫 근거 시각에서 플레이어가 뜬다
        srcFirst = await iframe.getAttribute("src");
      }
    }
    expect(await iframe.getAttribute("src")).toBe(srcFirst); // 이후 이동은 플레이어를 다시 만들지 않는다
  });

  for (const width of [375, 1440]) {
    test(`가로 스크롤 없음 ${width}px ${path} (읽기 화면)`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.goto(path);
      await expect(page.getByTestId("lecture-reading-view")).toBeVisible();
      const overflow = await page.evaluate(() => {
        const widest = [...document.querySelectorAll<HTMLElement>("body *")]
          .filter((el) => el.getBoundingClientRect().right > window.innerWidth + 1)
          .filter((el) => !el.closest(".katex-display, pre, table, .overflow-x-auto, .truncate"))
          .slice(0, 3)
          .map((el) => `${el.tagName}.${el.className}`.slice(0, 120));
        return { sw: document.documentElement.scrollWidth, bw: document.body.scrollWidth, vw: window.innerWidth, widest };
      });
      expect(overflow.widest, JSON.stringify(overflow)).toEqual([]);
      expect(Math.max(overflow.sw, overflow.bw)).toBeLessThanOrEqual(overflow.vw);
    });
  }
}

test("데스크톱에서 영상·목차가 스크롤을 따라 고정된다 (lg:sticky, 조상에 overflow-x: hidden 이 없어야 한다)", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(LECTURES[0]);
  const sticky = page.getByTestId("lecture-reading-view").locator("aside > div").first();
  await page.mouse.wheel(0, 3000);
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(2000);
  const top = await sticky.evaluate((el) => el.getBoundingClientRect().top);
  expect(top).toBeGreaterThanOrEqual(0);
  expect(top).toBeLessThanOrEqual(100); // lg:top-20 = 80px
});
