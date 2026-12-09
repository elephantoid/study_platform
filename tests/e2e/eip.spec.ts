import { test, expect, demoLogin } from "./fixtures";

/**
 * 정보처리기사 필기(eip) 4지선다 풀이와 대시보드 (CONTRACT §3.2, docs/API.md §5).
 * 파일 모드는 서버 액션이 content/ 의 정답 키로, API 모드는 POST /api/attempts 로 채점한다. 두 모드 모두 같은 테스트를 돈다.
 */
const MCQ = "/questions/eip-db-q017"; // 정답 ③ TRUNCATE (answerIndex 2)
const EXPLANATION = "TRUNCATE 는 구조를 남기고 전체 행을 비우는 DDL 이다";

test("제출 전에는 정답·해설이 HTML 에도 없다", async ({ page, request }) => {
  const html = await (await request.get(MCQ)).text();
  expect(html).toContain("TRUNCATE"); // 보기는 있다
  expect(html).not.toContain(EXPLANATION);
  expect(html).not.toContain("answerIndex");
  expect(html).not.toContain("correctIndex");

  await page.goto(MCQ);
  await expect(page.getByTestId("card-kind-badge")).toHaveAttribute("data-card-type", "mcq");
  await expect(page.getByTestId("mcq-result")).toHaveCount(0);
  await expect(page.getByTestId("mcq-submit-btn")).toBeDisabled();
  await expect(page.locator("main")).not.toContainText(EXPLANATION);
});

test("오답: 로그인 없이 채점되고, 정답·해설이 보이며 평점은 Again 으로 고정된다", async ({ page }) => {
  await page.goto(MCQ);
  await page.getByTestId("mcq-choice-0").click();
  await page.getByTestId("mcq-submit-btn").click();

  const result = page.getByTestId("mcq-result");
  await expect(result).toHaveAttribute("data-correct", "false");
  await expect(page.getByTestId("mcq-choice-2")).toHaveAttribute("data-state", "answer");
  await expect(page.getByTestId("mcq-choice-0")).toHaveAttribute("data-state", "wrong");
  await expect(page.getByTestId("mcq-explanation")).toContainText(EXPLANATION);
  await expect(page.getByTestId("mcq-review-concept")).toHaveAttribute("href", /\/questions\/eip-db-c\d{3}$/);
  await expect(page.getByTestId("mcq-review-concept")).toHaveAttribute("target", "_blank");

  await expect(page.getByTestId("fsrs-rate-1")).toBeEnabled();
  for (const r of [2, 3, 4]) await expect(page.getByTestId(`fsrs-rate-${r}`)).toBeDisabled();
  await expect(page.getByTestId("fsrs-rating-note")).toContainText("Again 으로 고정");
  await page.getByTestId("fsrs-rate-1").click();
  await expect(page.getByTestId("fsrs-rating-recorded")).toBeVisible();
});

test("정답: 평점 1–4 를 모두 고를 수 있다", async ({ page }) => {
  await page.goto(MCQ);
  await page.getByTestId("mcq-choice-2").click();
  await page.getByTestId("mcq-submit-btn").click();
  await expect(page.getByTestId("mcq-result")).toHaveAttribute("data-correct", "true");
  await expect(page.getByTestId("mcq-review-concept")).toHaveCount(0);
  for (const r of [1, 2, 3, 4]) await expect(page.getByTestId(`fsrs-rate-${r}`)).toBeEnabled();
});

test("대시보드: 4과목·과락 기준을 보이고, 푼 결과가 과목 정답률에 반영된다", async ({ page }) => {
  await page.goto("/roles/eip");
  await expect(page.getByTestId("eip-pass-rule")).toContainText("40점 이상");
  await expect(page.getByTestId("eip-pass-rule")).toContainText("8문항");
  await expect(page.getByTestId("eip-pass-rule")).toContainText("48문항");
  await expect(page.locator('[data-testid^="eip-subject-eip-w-"]')).toHaveCount(4);
  const db = page.getByTestId("eip-subject-eip-w-db");
  await expect(db).toHaveAttribute("data-status", "none");
  await expect(db.getByTestId("eip-subject-rate")).toContainText("아직 푼 문항 없음");

  await page.goto(MCQ);
  await page.getByTestId("mcq-choice-0").click();
  await page.getByTestId("mcq-submit-btn").click();
  await expect(page.getByTestId("mcq-result")).toBeVisible();

  await page.goto("/roles/eip");
  await expect(db.getByTestId("eip-subject-rate")).toContainText("0% (0/1");
  await expect(db).toHaveAttribute("data-status", "none"); // 5문항 미만은 판정하지 않는다
});

test("과목 링크는 그 과목의 하위 주요항목 카드까지 보여 준다", async ({ page }) => {
  await page.goto("/questions?topic=eip-w-db&type=quiz");
  const count = Number((await page.getByTestId("card-list-count").innerText()).replace(/\D/g, ""));
  expect(count).toBeGreaterThanOrEqual(80);
});

test.describe("복습 큐 (파일 모드 데모)", () => {
  test.skip(Boolean(process.env.STUDY_API_URL?.trim()), "API 모드 큐는 서버가 고른다");

  test("4지선다 카드는 정답 펼치기 대신 풀이로 평가하고, 오답이면 Again 만 고를 수 있다", async ({ page }) => {
    await page.goto("/review");
    await demoLogin(page);
    await page.getByRole("button", { name: /카드 #4/ }).click();
    const card = page.getByTestId("review-card");
    await expect(card).toHaveAttribute("data-card-id", "eip-db-q017");
    await expect(page.getByTestId("toggle-answer-btn")).toHaveCount(0);
    await expect(page.getByTestId("fsrs-rate-1")).toBeDisabled();

    await page.getByTestId("mcq-choice-1").click();
    await page.getByTestId("mcq-submit-btn").click();
    await expect(page.getByTestId("mcq-result")).toHaveAttribute("data-correct", "false");
    await expect(page.getByTestId("fsrs-rate-1")).toBeEnabled();
    await expect(page.getByTestId("fsrs-rate-3")).toBeDisabled();

    // AG 리뷰 #24 HIGH: 다른 카드에 갔다 돌아와도 채점 결과가 남고 다시 제출할 수 없다
    await page.getByRole("button", { name: /카드 #1/ }).click();
    await page.getByRole("button", { name: /카드 #4/ }).click();
    await expect(page.getByTestId("mcq-result")).toHaveAttribute("data-correct", "false");
    await expect(page.getByTestId("mcq-submit-btn")).toHaveCount(0);
    await expect(page.getByTestId("mcq-choice-2")).toHaveAttribute("data-state", "answer");
    await expect(page.getByTestId("fsrs-rate-3")).toBeDisabled();
    await expect(page.getByTestId("fsrs-rate-1")).toBeEnabled();
  });
});

test("대시보드에서 다른 직무·트랙으로 이동할 수 있다", async ({ page }) => {
  await page.goto("/roles/eip");
  const nav = page.getByTestId("track-nav");
  await expect(nav.getByRole("link", { name: "정보처리기사 필기" })).toHaveAttribute("aria-current", "page");
  await nav.getByRole("link", { name: "ML Engineer" }).click();
  await expect(page).toHaveURL(/\/roles\/mle$/);
});

test("루트 토픽으로 들어오면 토픽 선택에 표시되고 해제할 수 있다", async ({ page }) => {
  await page.goto("/questions?topic=eip-written&type=quiz");
  const select = page.getByTestId("card-list-topic");
  await expect(select).toHaveValue("eip-written");
  await select.selectOption("");
  await expect(page).not.toHaveURL(/topic=/);
});
