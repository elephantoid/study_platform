import { test, expect } from "./fixtures";

/** 약점 학습: 합격 준비도·오답노트·세부항목 정답률·약점 우선 연습. 기록은 localStorage 에 미리 심는다. */
const URL = "/eip/weak";
const DAY = 86_400_000;

type Mock = { at: string; seed: number; status: string; average: number; subjects: { id: string; name: string; score: number }[] };
const mock = (i: number, average: number, low: number): Mock => ({
  at: new Date(Date.UTC(2027, 0, i + 1)).toISOString(),
  seed: i + 1,
  status: "pass",
  average,
  subjects: ["eip-w-swdev", "eip-w-db", "eip-w-pl", "eip-w-ism"].map((id, k) => ({ id, name: id, score: k === 0 ? low : average })),
});

async function seed(page: import("@playwright/test").Page, history: object, mocks: Mock[]) {
  await page.addInitScript(
    ([h, m]) => {
      window.localStorage.setItem("study.mcq.history.v1", JSON.stringify(h));
      window.localStorage.setItem("study.eip.mocks.v1", JSON.stringify(m));
    },
    [history, mocks] as const
  );
}

test("기록이 없으면 준비 중이고 오답노트가 비어 있다", async ({ page }) => {
  await page.goto(URL);
  await expect(page.getByTestId("eip-readiness")).toHaveAttribute("data-ready", "false");
  await expect(page.getByTestId("eip-readiness-reason")).toContainText("3회 더");
  await expect(page.getByTestId("eip-wrong-note")).toContainText("비어 있습니다");
});

test("최근 3회가 기준을 넘으면 준비 완료, 한 과목이라도 50 미만이면 준비 중", async ({ page }) => {
  await seed(page, {}, [mock(0, 75, 55), mock(1, 72, 60), mock(2, 80, 70)]);
  await page.goto(URL);
  await expect(page.getByTestId("eip-readiness")).toHaveAttribute("data-ready", "true");

  const p2 = await page.context().newPage();
  await p2.addInitScript((m) => window.localStorage.setItem("study.eip.mocks.v1", JSON.stringify(m)), [mock(0, 75, 55), mock(1, 72, 45), mock(2, 80, 70)]);
  await p2.goto(URL);
  await expect(p2.getByTestId("eip-readiness")).toHaveAttribute("data-ready", "false");
  await expect(p2.getByTestId("eip-readiness-reason")).toContainText("1회가 기준");
});

test("틀린 문항은 오답노트·세부항목 정답률에 나오고 약점 연습의 첫 문항이 된다", async ({ page }) => {
  const at = new Date(Date.now() - DAY).toISOString();
  // eip-db-q037: 2.3.1(관계데이터베이스 모델)
  await seed(page, { "eip-db-q037": [{ correct: false, at }] }, []);
  await page.goto(URL);
  await expect(page.getByTestId("eip-wrong-eip-db-q037")).toBeVisible();
  await expect(page.getByTestId("eip-detail-2.3.1")).toHaveAttribute("data-risk", "true");
  await page.getByTestId("eip-weak-start").click();
  const cur = page.getByTestId("eip-weak-current");
  await expect(cur).toHaveAttribute("data-reason", "wrong");
  await expect(cur).toContainText("관계데이터베이스 모델");
  await expect(cur.getByTestId("mcq-solve")).toBeVisible();
  // 다시 풀어 맞히거나 틀리면 이력이 쌓인다
  await cur.locator('input[type="radio"]').first().check();
  await cur.getByRole("button", { name: /제출/ }).click();
  await expect.poll(() => page.evaluate(() => JSON.parse(localStorage.getItem("study.mcq.history.v1") ?? "{}")["eip-db-q037"]?.length)).toBe(2);
});

test("모의고사를 제출하면 결과가 기록되고, 미완료 회차는 준비도에 세지 않는다", async ({ page }) => {
  await page.goto("/eip/mock?seed=777");
  await page.getByTestId("mock-start").click();
  await page.locator('[data-testid^="mock-q-"]').first().locator('input[type="radio"]').first().check();
  await page.getByTestId("mock-submit").click();
  await page.getByTestId("mock-confirm-yes").click();
  await expect(page.getByTestId("mock-result")).toHaveAttribute("data-status", "incomplete");
  const saved = await page.evaluate(() => JSON.parse(localStorage.getItem("study.eip.mocks.v1") ?? "[]"));
  expect(saved).toHaveLength(1);
  expect(saved[0]).toMatchObject({ seed: 777, status: "incomplete" });
  expect(saved[0].subjects).toHaveLength(4);
  await page.getByTestId("mock-weak-link").click();
  await expect(page.getByTestId("eip-readiness-reason")).toContainText("0회");
});
