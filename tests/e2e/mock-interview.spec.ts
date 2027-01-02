import { test, expect } from "./fixtures";
import type { Page } from "@playwright/test";

/** layout.spec.ts 와 같은 방식: overflow-x: clip 에 가려지지 않게 요소 경계로 잰다. */
async function expectNoOverflow(page: Page) {
  const o = await page.evaluate(() => {
    const widest = [...document.querySelectorAll<HTMLElement>("body *")]
      .filter((el) => el.getBoundingClientRect().right > window.innerWidth + 1)
      .filter((el) => !el.closest(".katex-display, pre, table, .overflow-x-auto, .truncate"))
      .slice(0, 3)
      .map((el) => `${el.tagName}.${el.className}`.slice(0, 120));
    return { sw: document.documentElement.scrollWidth, vw: window.innerWidth, widest };
  });
  expect(o.widest, JSON.stringify(o)).toEqual([]);
  expect(o.sw).toBeLessThanOrEqual(o.vw);
}

/**
 * /interview 모의면접 (docs/API.md §6, docs/INTERVIEW_RESEARCH.md §3.3·§3.4).
 * - 파일 모드(CI `ui`): 저장소가 없어 안내만 보인다.
 * - API 모드(CI `parity`: Rust 서버 + SQLite): 준비도 6영역. 면접 카드가 있는 영역이 있으면
 *   영역 선택 → 타이머(가짜 시계) → 시간 끝 자동 공개 → 자가평가 → 끝내기 → 준비도 갱신까지 돈다.
 *   카드가 아직 없으면(콘텐츠 PR 전) 흐름 테스트는 건너뛰고, 시작 버튼이 막혀 있는지만 본다.
 */
const API_MODE = Boolean(process.env.STUDY_API_URL?.trim());

test.describe.configure({ mode: "serial" });

test.describe("파일 모드", () => {
  test.skip(API_MODE, "STUDY_API_URL 이 있으면 API 모드 테스트가 대신한다");

  test("API 서버가 필요하다는 안내를 보이고 크래시하지 않는다", async ({ page }) => {
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto("/interview");
    await expect(page.getByTestId("mock-file-mode-notice")).toBeVisible();
    await expect(page.getByTestId("mock-interview")).toHaveCount(0);
    expect(errors).toEqual([]);
  });
});

test.describe("API 모드", () => {
  test.skip(!API_MODE, "STUDY_API_URL(Rust 서버)이 있어야 한다");

  test("준비도는 6영역을 보이고, 카드가 없는 영역은 고를 수 없다", async ({ page }) => {
    await page.goto("/interview");
    await expect(page.getByTestId("readiness-panel")).toBeVisible();
    // STUDY_AI_READINESS 가 꺼진 기본값: 자기평가 점수로 센다는 표시가 붙는다.
    await expect(page.getByTestId("readiness-basis")).toHaveText("자기평가 기준");
    for (const d of ["coding", "cs", "sd", "ml", "mlsd", "llm"]) await expect(page.getByTestId(`readiness-${d}`)).toBeVisible();
    const enabled = await page.locator("[data-testid^=mock-domain-]:enabled").count();
    if (enabled === 0) {
      await expect(page.getByTestId("mock-start")).toBeDisabled();
      await expect(page.getByTestId("mock-pool-empty")).toBeVisible();
    } else {
      await expect(page.getByTestId("mock-start")).toBeEnabled();
    }
  });

  test("시간이 끝나면 답이 자동 공개되고, 점수를 매기고 끝내면 준비도가 갱신된다", async ({ page }) => {
    await page.clock.install();
    await page.goto("/interview");
    const domain = page.locator("[data-testid^=mock-domain-]:enabled").first();
    test.skip((await domain.count()) === 0, "면접 카드가 아직 없다 (콘텐츠 PR 에서 켜진다)");
    const id = (await domain.getAttribute("data-testid"))!.replace("mock-domain-", "");

    await domain.click();
    await page.getByTestId("mock-start").click();
    await expect(page.getByTestId("mock-question")).toBeVisible();
    await expect(page.getByTestId("mock-timer")).toBeVisible();
    await expect(page.getByTestId("mock-answer")).toHaveCount(0);
    await expect(page.getByTestId("mock-score-3")).toHaveCount(0);

    // 가장 짧은 제안 시간(concept 3분) 전에는 공개되지 않는다.
    await page.clock.runFor(170 * 1000);
    await expect(page.getByTestId("mock-answer")).toHaveCount(0);
    // 가장 긴 제안 시간(설계 사례 35분)보다 길게 돌리면 자동 공개된다.
    await page.clock.runFor(36 * 60 * 1000);
    await expect(page.getByTestId("mock-answer")).toBeVisible();
    await expect(page.getByTestId("mock-core-answer")).not.toBeEmpty();
    await expect(page.getByTestId("mock-pitfalls")).toBeVisible();

    await page.getByTestId("mock-score-3").click();
    await expect(page.getByTestId("mock-score-3")).toHaveAttribute("aria-pressed", "true");
    await expect(page.getByTestId("mock-score-1")).toBeDisabled();
    await page.getByTestId("mock-finish").click();
    await expect(page.getByTestId("mock-summary")).toBeVisible();
    await expect(page.getByTestId("mock-summary-average")).toHaveText("3.00");
    const after = await page.getByTestId(`readiness-${id}`).locator("dd").nth(1).innerText();
    // 방금 점수를 매긴 카드가 들어가 있다 (같은 카드를 예전에 답했으면 수는 그대로일 수 있다).
    expect(Number(after.split("/")[0])).toBeGreaterThanOrEqual(1);
  });

  for (const width of [375, 1440]) {
    test(`문항·공개 화면에 가로 스크롤이 없다 ${width}px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.goto("/interview");
      const domain = page.locator("[data-testid^=mock-domain-]:enabled").first();
      test.skip((await domain.count()) === 0, "면접 카드가 아직 없다");
      await domain.click();
      await page.getByTestId("mock-start").click();
      await expect(page.getByTestId("mock-question")).toBeVisible();
      await expectNoOverflow(page);
      await page.getByTestId("mock-reveal").click();
      await expect(page.getByTestId("mock-answer")).toBeVisible();
      await expectNoOverflow(page);
    });
  }
});
