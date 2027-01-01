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

/** 문서 폭뿐 아니라 요소 경계도 잰다: 바깥 레이아웃이 overflow-x: clip 이라 문서 폭만으로는 잘림을 못 본다. */
async function expectNoOverflow(page: Page) {
  const o = await page.evaluate(() => {
    const widest = [...document.querySelectorAll<HTMLElement>("[data-testid^=ai-] *, [data-testid^=ai-]")]
      .filter((el) => el.getBoundingClientRect().right > window.innerWidth + 1)
      .slice(0, 3)
      .map((el) => `${el.tagName}.${el.className}`.slice(0, 120));
    return { sw: document.documentElement.scrollWidth, vw: window.innerWidth, widest };
  });
  expect(o.widest, JSON.stringify(o)).toEqual([]);
  expect(o.sw).toBeLessThanOrEqual(o.vw);
}

/** 카드 frontmatter 의 채점 기준 desc (인용이 *그 필드* 에 있는지 본다). */
function criterionDesc(card: string, id: string): string {
  const m = new RegExp(`\\{ id: ${id}, desc: "([^"]+)"`).exec(card);
  if (!m) throw new Error(`criterion ${id} not in card`);
  return m[1];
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
    // 안내·본문은 hydration 뒤에야 그려진다 (서버 렌더는 둘 다 없음). 둘 중 하나가 보일 때까지 기다린 뒤 고른다
    // (바로 isVisible() 로 보면 안내가 뜨기 전이라 건너뛰고, 뒤늦게 뜬 안내가 시작 버튼을 가린다).
    const ok = page.getByTestId("ai-notice-ok");
    const start = page.getByTestId("ai-start");
    await expect(ok.or(start).first()).toBeVisible();
    if (await ok.isVisible()) await ok.click();
    await start.click();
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

  test("모델 답이 틀리면 오류를 보이고 답을 입력란에 남긴다. 다시 보내면 이어진다", async ({ page }) => {
    await open(page);
    const text = "accuracy 와 recall 을 봅니다. 모델오류";
    await page.getByTestId("ai-draft").fill(text);
    await page.getByTestId("ai-send").click();
    await expect(page.getByTestId("ai-error")).toBeVisible();
    await expect(page.getByTestId("ai-answer")).toHaveCount(0);
    await expect(page.getByTestId("ai-draft")).toHaveValue(text);
    await expect(page.getByTestId("ai-draft")).toBeFocused();
    await answer(page, "accuracy 와 recall 을 봅니다.");
    await expect(page.getByTestId("ai-error")).toHaveCount(0);
    await expect(page.getByTestId("ai-question").last()).toHaveAttribute("data-target", "criterion:c3");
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

    await expect(page.getByTestId("ai-score").getByRole("heading", { name: "채점 결과" })).toBeFocused();

    // 카드 인용은 칩이 가리키는 바로 그 필드 안에 있어야 한다.
    const card = readFileSync(join(process.cwd(), "content/questions/machine-learning", `${CARD}.md`), "utf8");
    const chips = page.locator("[data-field]");
    expect(await chips.count()).toBeGreaterThan(0);
    for (const chip of await chips.all()) {
      const field = (await chip.getAttribute("data-field")) ?? "";
      const quote = (await chip.getByTestId("ai-basis-quote").textContent()) ?? "";
      const id = /^rubric\.criteria\.(.+)$/.exec(field)?.[1];
      expect(id, `가짜 Ollama 는 기준 필드만 인용한다: ${field}`).toBeTruthy();
      expect(criterionDesc(card, id!), `${field} 에 "${quote}"`).toContain(quote);
    }
    // 기준마다 답 인용이 있고, 그 인용은 실제 답 안에 있다.
    const answers = (await page.getByTestId("ai-answer").allTextContents()).join("\n");
    const evidence = await page.getByTestId("ai-evidence-quote").allTextContents();
    expect(evidence).toHaveLength(3);
    for (const q of evidence) expect(answers).toContain(q);
    await expectNoOverflow(page);
  });

  test.describe("화이트보드 (B1)", () => {
    /** 64×48 PNG (선 두 줄). 가짜 Ollama 는 픽셀을 보지 않지만, 브라우저가 실제로 디코드·재인코딩한다. */
    const PNG = Buffer.from(
      "iVBORw0KGgoAAAANSUhEUgAAAEAAAAAwCAIAAAAuKetIAAAA7klEQVR4nNXXyQ7DIAwEUP//T6eHSlHVJSVmPAv3wDwRwK6qOrpj51vUqJ0cLoB2FCNAL40XoBHIDnA3kyPgVixTwHoyX8BiOGvASj53wN+IAYDrlBmAi6AxgF9ZkwBf44YBPhPnAd5CRwJec6cCzujBgGf6bED8DphsAmAHtAbMLyQ0wM6AyoA8xBID+BbiG/DXKNkw8g4wDVMPGc0w+BJzDLOlBMEwXgtNGxjF3KiBVI3OGXjl9JCB2g9MGNgNDdwg6MiwBk1LCTTIemKUQdnUQwziBIAZtMsDtlG4NmQeC8DWhSZZFTibEaA34QOLrsIcL417XgAAAABJRU5ErkJggg==",
      "base64"
    );

    async function openWhiteboard(page: Page) {
      await page.goto(URL);
      // open() 과 같이: 안내·본문 중 하나가 hydration 뒤 보일 때까지 기다린다.
      const ok = page.getByTestId("ai-notice-ok");
      const mode = page.getByTestId("ai-mode-whiteboard");
      await expect(ok.or(mode).first()).toBeVisible();
      if (await ok.isVisible()) await ok.click();
      await mode.click();
      await expect(page.getByTestId("wb-input")).toBeVisible();
    }

    test("사진을 읽고, 판독을 고치고, 설명으로 시작한다. 판독 글은 점수 근거가 아니다", async ({ page }) => {
      await openWhiteboard(page);
      await page.getByTestId("wb-photo").setInputFiles({ name: "board.png", mimeType: "image/png", buffer: PNG });
      await page.getByTestId("wb-read").click();
      const summary = page.getByTestId("wb-summary");
      await expect(summary).toHaveValue(/데이터 → 모델/);
      await summary.fill("데이터 → 모델 → 평가 (accuracy, recall, 조화평균)");
      await page.getByTestId("wb-explanation").fill("그림처럼 데이터를 모델에 넣고 평가합니다.");
      await page.getByTestId("wb-start").click();
      await expect(page.getByTestId("ai-drawing")).toContainText("조화평균");
      await expect(page.getByTestId("ai-answer")).toHaveCount(1);
      // 판독 글에만 키워드가 있다: 인용은 <answer> 안에서만 찾으므로 c1 이 빠진 것으로 나온다.
      await expect(page.getByTestId("ai-question").last()).toHaveAttribute("data-target", "criterion:c1");
      // 끝까지 가서 채점해도 판독 글의 키워드는 점수가 되지 않는다 (채점 호출에는 판독 글이 아예 안 간다).
      for (const text of ["잘 모르겠습니다.", "역시 모르겠습니다."]) {
        const before = await page.getByTestId("ai-answer").count();
        await page.getByTestId("ai-draft").fill(text);
        await page.getByTestId("ai-send").click();
        await expect(page.getByTestId("ai-answer")).toHaveCount(before + 1);
      }
      await page.getByTestId("ai-grade-early").or(page.getByTestId("ai-grade")).first().click();
      await expect(page.getByTestId("ai-total")).toContainText(/^0\b/);
      await expectNoOverflow(page);
    });

    test("펜으로 그려서 읽는다. 읽은 뒤 다시 그리면 판독을 버린다", async ({ page }, testInfo) => {
      await openWhiteboard(page);
      await page.getByTestId("wb-source-pen").click();
      const canvas = page.getByTestId("wb-canvas");
      // 모바일은 손가락(pointerType touch), 데스크톱은 마우스로 긋는다.
      const touch = Boolean(testInfo.project.use.hasTouch);
      async function stroke(dx: number) {
        // 판독이 나타나며 포커스가 옮겨 가면 화면이 움직인다: 매번 가운데로 두고 다시 잰다 (위 고정 헤더를 피한다).
        await canvas.evaluate((c) => c.scrollIntoView({ block: "center" }));
        const box = (await canvas.boundingBox())!;
        const [x0, y0, x1, y1] = [box.x + box.width * 0.25 + dx, box.y + box.height * 0.3, box.x + box.width * 0.6, box.y + box.height * 0.7];
        if (touch) {
          // 실제 터치 입력 (CDP): 브라우저가 pointerType "touch" 이벤트를 만든다.
          const cdp = await page.context().newCDPSession(page);
          const at = (t: number) => [{ x: x0 + (x1 - x0) * t, y: y0 + (y1 - y0) * t }];
          await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: at(0) });
          for (let i = 1; i <= 5; i++) await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: at(i / 5) });
          await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
          await cdp.detach();
        } else {
          await page.mouse.move(x0, y0);
          await page.mouse.down();
          await page.mouse.move(x1, y1, { steps: 5 });
          await page.mouse.up();
        }
      }
      await stroke(0);
      await expect(page.getByTestId("wb-undo")).toBeEnabled();
      const inked = await canvas.evaluate((c: HTMLCanvasElement) => {
        const d = c.getContext("2d")!.getImageData(0, 0, c.width, c.height).data;
        for (let i = 0; i < d.length; i += 4) if (d[i] < 128) return true;
        return false;
      });
      expect(inked, "the stroke reached the canvas").toBe(true);
      await page.getByTestId("wb-read").click();
      await expect(page.getByTestId("wb-summary")).toHaveValue(/데이터 → 모델/);
      await expect(page.getByTestId("wb-summary")).toBeFocused();
      await stroke(40);
      await expect(page.getByTestId("wb-summary")).toHaveCount(0);
      await expect(page.getByTestId("wb-start")).toBeDisabled();
      await expectNoOverflow(page);
    });

    test("그림 없이 설명만으로 시작한다", async ({ page }) => {
      await openWhiteboard(page);
      await page.getByTestId("wb-source-text").click();
      await expect(page.getByTestId("wb-read")).toHaveCount(0);
      await expect(page.getByTestId("wb-start")).toBeDisabled();
      await page.getByTestId("wb-explanation").fill("클래스 불균형에서 accuracy 와 recall 을 봅니다.");
      await page.getByTestId("wb-start").click();
      await expect(page.getByTestId("ai-drawing")).toHaveCount(0);
      await expect(page.getByTestId("ai-question").last()).toHaveAttribute("data-target", "criterion:c3");
    });
  });

  test.describe("손코딩 (B2)", () => {
    // 카드 e2e-code-01 은 비공개 오버레이(tests/e2e/fixtures/coding-overlay)에만 있다. 서버가 STUDY_JUDGE_SOCKET 으로 채점기를 본다.
    test.skip(process.env.STUDY_CODING_E2E !== "1", "STUDY_CODING_E2E=1 + 오버레이 + 채점기 소켓이 있어야 한다");
    const CODE_URL = "/interview/ai/e2e-code-01";
    const WRONG = "def pair_sum(a, t):\n    return [0, 1]";
    const RIGHT = [
      "# 투 포인터: 양 끝에서 좁힌다",
      "def pair_sum(a, t):",
      "    lo, hi = 0, len(a) - 1",
      "    while lo < hi:",
      "        s = a[lo] + a[hi]",
      "        if s == t:",
      "            return [lo, hi]",
      "        if s < t:",
      "            lo += 1",
      "        else:",
      "            hi -= 1",
      "    return None",
    ].join("\n");

    async function openCode(page: Page) {
      await page.goto(CODE_URL);
      // open() 과 같이: 안내·본문 중 하나가 hydration 뒤 보일 때까지 기다린다.
      const ok = page.getByTestId("ai-notice-ok");
      const mode = page.getByTestId("ai-mode-code");
      await expect(ok.or(mode).first()).toBeVisible();
      if (await ok.isVisible()) await ok.click();
      await mode.click();
      await expect(page.getByTestId("code-problem-title")).toHaveText("정렬 배열 두 수의 합");
    }

    test("숨은 테스트를 돌려 틀린 곳을 보고, 고친 코드와 설명으로 면접한다. 코드도 인용 근거다", async ({ page }) => {
      await openCode(page);
      const editor = page.getByTestId("code-editor");
      // Tab 은 공백 4칸을 넣고 포커스를 지킨다.
      await editor.click();
      await page.keyboard.press("Tab");
      await expect(editor).toHaveValue("    ");
      await expect(editor).toBeFocused();

      await editor.fill(WRONG);
      await page.getByTestId("code-run").click();
      await expect(page.getByTestId("code-failure")).toBeVisible();
      await expect(page.getByTestId("code-passed")).not.toHaveText("4");

      await editor.fill(RIGHT);
      await expect(page.getByTestId("code-result")).toHaveCount(0);
      await page.getByTestId("code-run").click();
      await expect(page.getByTestId("code-passed")).toHaveText("4");
      await expect(page.getByTestId("code-failure")).toHaveCount(0);

      await expect(page.getByTestId("code-start")).toBeDisabled();
      await page.getByTestId("code-explanation").fill("한 번만 훑으므로 시간 O(n) 입니다.");
      await page.getByTestId("code-start").click();

      // 서버가 시작할 때 코드를 다시 돌린 결과가 세션에 남는다.
      await expect(page.getByTestId("ai-judge")).toContainText("4/4");
      await expect(page.getByTestId("ai-code")).toContainText("return [lo, hi]");
      await expect(page.getByTestId("ai-answer")).toHaveCount(1);
      // c1 은 코드 주석, c2 는 설명에서 나왔다: 남은 c3 를 묻는다.
      await expect(page.getByTestId("ai-question").last()).toHaveAttribute("data-target", "criterion:c3");
      for (const text of ["잘 모르겠습니다.", "역시 모르겠습니다."]) {
        const before = await page.getByTestId("ai-answer").count();
        await page.getByTestId("ai-draft").fill(text);
        await page.getByTestId("ai-send").click();
        await expect(page.getByTestId("ai-answer")).toHaveCount(before + 1);
      }
      await page.getByTestId("ai-grade-early").or(page.getByTestId("ai-grade")).first().click();
      // c1(4) + c2(3). 숨은 테스트 통과는 점수에 섞이지 않는다.
      await expect(page.getByTestId("ai-total")).toContainText(/^7\b/);
      await expectNoOverflow(page);
    });

    test("채점 기준 카드에 손코딩 문제가 없으면 코드 모드를 보이지 않는다", async ({ page }) => {
      await page.goto(URL);
      const ok = page.getByTestId("ai-notice-ok");
      const board = page.getByTestId("ai-mode-whiteboard");
      await expect(ok.or(board).first()).toBeVisible();
      if (await ok.isVisible()) await ok.click();
      await expect(board).toBeVisible();
      await expect(page.getByTestId("ai-mode-code")).toHaveCount(0);
    });
  });
});
