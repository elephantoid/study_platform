import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test, expect } from "./fixtures";
import type { Page } from "@playwright/test";

/**
 * AI 면접관 /interview/ai/[cardId] (docs/AI_INTERVIEWER.md §7, docs/API.md §8.3).
 * - 파일 모드(CI `ui`): 저장소가 없다는 안내. 채점 기준 없는 카드는 막는다. Host 허용 목록.
 * - API 모드, AI 꺼짐(CI `parity` 본 실행: 토큰 없음): "로컬 모델을 쓸 수 없음" + 자가평가 링크.
 * - AI 모드(CI `parity` 의 AI 단계, STUDY_AI_E2E=1): Rust 서버 + 가짜 Ollama(tests/e2e/ollama-mock.ts).
 *   가짜는 키워드로 판정한다 (accuracy → c1, recall → c2, 조화평균 → c3).
 */
const API_MODE = Boolean(process.env.STUDY_API_URL?.trim());
const AI_MODE = API_MODE && process.env.STUDY_AI_E2E === "1";
const CARD = "cme295-2025au-l01-q01";
const URL = `/interview/ai/${CARD}`;

test.describe.configure({ mode: "serial" });

async function expectNoOverflow(page: Page) {
  const o = await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, vw: window.innerWidth }));
  expect(o.sw, JSON.stringify(o)).toBeLessThanOrEqual(o.vw);
}

test("허용 목록 밖 Host 는 400 (DNS rebinding)", async ({ request }) => {
  const bad = await request.get("/interview", { headers: { host: "evil.example" } });
  expect(bad.status()).toBe(400);
  const ok = await request.get("/interview", { headers: { host: "localhost:3100" } });
  expect(ok.status()).toBe(200);
});

test("채점 기준이 없는 카드는 AI 면접관을 열지 않는다", async ({ page }) => {
  await page.goto("/interview/ai/eip-sw-q014");
  await expect(page.getByTestId("ai-not-gradable")).toBeVisible();
});

test.describe("파일 모드", () => {
  test.skip(API_MODE, "STUDY_API_URL 이 있으면 다른 테스트가 대신한다");
  test("API 서버가 필요하다는 안내", async ({ page }) => {
    await page.goto(URL);
    await expect(page.getByTestId("ai-file-mode-notice")).toBeVisible();
    await expect(page.getByTestId("ai-interviewer")).toHaveCount(0);
  });
});

test.describe("API 모드, AI 꺼짐", () => {
  test.skip(!API_MODE || AI_MODE, "토큰 없는 Rust 서버에서만");
  test("로컬 모델을 쓸 수 없으면 자가평가로 보낸다", async ({ page }) => {
    await page.goto(URL);
    await expect(page.getByTestId("ai-unavailable")).toBeVisible();
    await expect(page.getByTestId("ai-self-grade-link")).toHaveAttribute("href", `/questions/${CARD}`);
  });
});

test.describe("AI 모드", () => {
  test.skip(!AI_MODE, "STUDY_AI_E2E=1 + 토큰 있는 Rust 서버 + 가짜 Ollama 가 있어야 한다");

  async function open(page: Page) {
    await page.goto(URL);
    const ok = page.getByTestId("ai-notice-ok");
    if (await ok.isVisible().catch(() => false)) await ok.click();
    await page.getByTestId("ai-start").click();
    await expect(page.getByTestId("ai-question").first()).toHaveAttribute("data-target", "main");
  }

  async function answer(page: Page, text: string) {
    const before = await page.getByTestId("ai-answer").count();
    await page.getByTestId("ai-draft").fill(text);
    await page.getByTestId("ai-send").click();
    await expect(page.getByTestId("ai-answer")).toHaveCount(before + 1);
  }

  test("첫 실행 안내는 한 번만 보인다", async ({ page }) => {
    await page.goto(URL);
    await expect(page.getByTestId("ai-notice")).toBeVisible();
    await expect(page.getByTestId("ai-notice")).toContainText("참고용");
    await page.getByTestId("ai-notice-ok").click();
    await expect(page.getByTestId("ai-start")).toBeVisible();
    await page.reload();
    await expect(page.getByTestId("ai-start")).toBeVisible();
    await expect(page.getByTestId("ai-notice")).toHaveCount(0);
  });

  test("꼬리질문이 답에 따라 달라진다: F1 이 빠지면 c3, accuracy 가 빠지면 c1", async ({ page }) => {
    for (const [text, target] of [
      ["클래스가 불균형하면 accuracy 가 높게 나와도 믿을 수 없어서 precision 과 recall 을 봅니다.", "criterion:c3"],
      ["precision 과 recall 을 보고, 둘의 조화평균 인 F1 으로 요약합니다.", "criterion:c1"],
    ]) {
      await open(page);
      await answer(page, text);
      await expect(page.getByTestId("ai-question").last()).toHaveAttribute("data-target", target);
    }
  });

  test("끝까지 답하고 채점하면 근거 인용이 카드 필드에 실제로 있다 (모바일 포함 가로 스크롤 없음)", async ({ page }) => {
    await open(page);
    // mustHave(accuracy·precision·recall·클래스 불균형)가 다 있어야 합격선이다 (GRADER: 빠지면 partial 로 묶인다).
    await answer(page, "클래스 불균형 데이터에서는 accuracy 만 보면 안 되고 precision 과 recall 도 봐야 합니다.");
    await expect(page.getByTestId("ai-question").last()).toHaveAttribute("data-target", "criterion:c3");
    // 최소 꼬리질문(2) 전에는 일찍 끝낼 수 없다.
    await expect(page.getByTestId("ai-grade-early")).toHaveCount(0);
    await answer(page, "F1 은 precision 과 recall 의 조화평균 입니다.");
    for (let i = 0; i < 4 && (await page.getByTestId("ai-grade").count()) === 0; i++) {
      await answer(page, "accuracy, recall, 조화평균 모두 설명했습니다.");
    }
    await expectNoOverflow(page);
    await page.getByTestId("ai-grade").click();
    await expect(page.getByTestId("ai-score")).toBeVisible();
    await expect(page.getByTestId("ai-total")).toHaveText("10");
    await expect(page.getByTestId("ai-verdict")).toHaveText("합격선");
    await expect(page.getByTestId("ai-outside-note")).toContainText("점수에 반영하지 않음");
    await expect(page.getByTestId("ai-axis-depth")).toContainText("근거 없음");

    const card = readFileSync(join(process.cwd(), "content/questions/machine-learning", `${CARD}.md`), "utf8");
    const basis = page.getByTestId("ai-basis-quote");
    await expect(basis.first()).toBeVisible();
    for (const q of await basis.allTextContents()) expect(card, `인용 "${q}" 이 카드에 있어야 한다`).toContain(q);
    const answers = (await page.getByTestId("ai-answer").allTextContents()).join("\n");
    for (const q of await page.getByTestId("ai-evidence-quote").allTextContents()) expect(answers).toContain(q);
    await expectNoOverflow(page);
  });
});
