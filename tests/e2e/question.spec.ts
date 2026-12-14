import { test, expect } from "./fixtures";

const OPEN = "/questions/cs329z-2026au-l01-q01"; // open, draft, 꼬리질문 없음
const CONCEPT = "/questions/boost-algo-004"; // concept, 꼬리질문 3개

test("없는 문항 id 는 다른 문항이 아니라 404", async ({ page }) => {
  const res = await page.goto("/questions/does-not-exist");
  expect(res?.status()).toBe(404);
});

// 화면 기준 검사다. modelAnswerKo 는 API.md 의 공개 필드라 페이지 데이터(RSC props)에는 들어 있다 (재리뷰 N4).
// 로그인 없이 답한다 (단일 사용자 앱, CONTRACT §5 2026-12-10 개정).
test("퀴즈 카드: 로그인 없이 답하고, 제출 전에는 결과·모범답안이 없고, 제출 뒤에도 점수를 지어내지 않는다", async ({ page }) => {
  await page.goto(OPEN);
  await expect(page.getByTestId("guest-auth-gate")).toHaveCount(0);
  await expect(page.getByTestId("model-answer")).toHaveCount(0);
  await expect(page.locator("main")).not.toContainText("기반 LLM 코어 위에");
  await expect(page.getByTestId("card-kind-badge")).toHaveAttribute("data-card-type", "open");
  await expect(page.locator("#main-open-answer")).toHaveValue("");
  await expect(page.getByTestId("answer-result-panel")).toHaveCount(0);
  await expect(page.getByTestId("submit-main-answer-btn")).toBeDisabled();

  await page.locator("#main-open-answer").fill("asdf");
  await page.getByTestId("submit-main-answer-btn").click();
  const panel = page.getByTestId("answer-result-panel");
  await expect(panel.getByTestId("grading-pending")).toContainText("draft");
  await expect(panel.getByTestId("model-answer")).toContainText("기반 LLM 코어 위에");
  await expect(panel.getByTestId("grading-pending")).not.toContainText(/\d+\s*\/\s*10점|PASS|포함됨/);
  // 점수는 학습자가 표시한 만큼만: 표시 전 자가 채점은 0점이다.
  await expect(panel.getByTestId("rubric-self-grade-result")).toContainText(/자가 채점 0 \/ \d+점/);
  await expect(panel.getByTestId("fsrs-rate-3")).toBeEnabled();
  // 고르기 전에는 어느 평점도 눌린 상태가 아니고, 고른 평점만 ✓ 로 표시된다.
  for (const r of [1, 2, 3, 4]) await expect(panel.getByTestId(`fsrs-rate-${r}`)).toHaveAttribute("aria-pressed", "false");
  await panel.getByTestId("fsrs-rate-3").click();
  await expect(panel.getByTestId("fsrs-rate-3")).toHaveAttribute("aria-pressed", "true");
  await expect(panel.getByTestId("fsrs-rate-3")).toContainText("✓");
  await expect(panel.getByTestId("fsrs-rate-4")).not.toContainText("✓");
});

test("퀴즈 카드: 꼬리질문은 로그인 없이 제출 뒤에 열린다 (io-mlsd-q01)", async ({ page }) => {
  await page.goto("/questions/io-mlsd-q01");
  await expect(page.getByTestId("followup-questions-section")).toHaveCount(0);
  await page.locator("#main-open-answer").fill("요구사항부터 확인한다");
  await page.getByTestId("submit-main-answer-btn").click();
  await expect(page.getByTestId("model-answer")).toBeVisible();
  await expect(page.getByTestId("followup-questions-section")).toBeVisible();
  await page.getByTestId("followup-input-1").fill("후보 생성과 랭킹");
  await page.getByTestId("followup-submit-1").click();
  await expect(page.getByTestId("followup-reveal-1")).toContainText("후보 생성");
});

test("개념 카드: 채점 없이 해설을 펼친 뒤에만 꼬리질문이 열린다", async ({ page }) => {
  await page.goto(CONCEPT);
  await expect(page.getByTestId("card-kind-badge")).toHaveAttribute("data-card-type", "concept");
  await expect(page.getByTestId("quiz-card-body")).toHaveCount(0);
  await expect(page.getByTestId("followup-questions-section")).toHaveCount(0);
  await expect(page.getByTestId("concept-explanation")).toHaveCount(0);

  await page.getByTestId("reveal-explanation-btn").click();
  await expect(page.getByTestId("concept-explanation").getByTestId("markdown")).toBeVisible();
  await expect(page.getByTestId("answer-result-panel")).toHaveCount(0);
  await expect(page.getByTestId("followup-questions-section")).toBeVisible();

  // 꼬리질문 키워드·모범답안은 답을 확정하기 전에는 없다.
  const f1 = page.getByTestId("followup-card-1");
  await expect(f1).not.toContainText("크기 k+1 최소 힙");
  await expect(page.getByTestId("followup-submit-1")).toBeDisabled();
  await page.getByTestId("followup-input-1").fill("asdf");
  await page.getByTestId("followup-submit-1").click();
  await expect(page.getByTestId("followup-reveal-1")).toContainText("크기 k+1 최소 힙");
  await expect(f1).not.toContainText(/\d+\s*\/\s*10점|포함됨/);
});

test("마크다운은 서식으로 렌더링되고 수식은 KaTeX 로 그린다", async ({ page }) => {
  await page.goto(CONCEPT);
  await page.getByTestId("reveal-explanation-btn").click();
  await expect(page.getByTestId("concept-explanation").locator("p, li, h2, h3").first()).toBeVisible();
  await expect(page.locator(".katex").first()).toBeVisible();
});

test("문항 목록은 개념/퀴즈를 type 으로 나눈다", async ({ page }) => {
  const kinds = (t: string) => page.locator("main li > span:first-child > div").filter({ hasText: new RegExp(`^${t}$`) });
  await page.goto("/questions?type=concept");
  await expect(kinds("개념").first()).toBeVisible();
  await expect(kinds("퀴즈")).toHaveCount(0);
  await page.goto("/questions?type=quiz");
  await expect(kinds("퀴즈").first()).toBeVisible();
  await expect(kinds("개념")).toHaveCount(0);
});

// 회귀: $O(ElogV)$ 처럼 맨 log 를 쓰면 KaTeX 가 l·o·g 이탤릭 곱으로 그린다. \log 는 연산자(mop)로 그린다.
test("해설 수식의 log 는 연산자로 렌더링된다 (boost-algo-016)", async ({ page }) => {
  await page.goto("/questions/boost-algo-016");
  await page.getByTestId("reveal-explanation-btn").click();
  const explanation = page.getByTestId("concept-explanation");
  await expect(explanation.locator(".katex .mop", { hasText: "log" }).first()).toBeVisible();
  await expect(explanation.locator(".katex-mathml annotation", { hasText: "ElogV" })).toHaveCount(0);
});

// 회귀: 맨 max·min·exp·Pr 도 log 와 같다. 연산자(mop)로 그려지고, 무한대는 ∞ 로 남는지 함께 본다.
for (const [id, op] of [
  ["io-mlc-c01", "max"], // boost-dl-005 는 2026-12-14 숨김(P0 잔존). 숨김을 풀면 되돌린다
  ["boost-algo-017", "min"],
  ["boost-dist-005", "exp"],
  ["boost-stat-025", "Pr"],
] as const) {
  test(`해설 수식의 ${op} 는 연산자로 렌더링된다 (${id})`, async ({ page }) => {
    await page.goto(`/questions/${id}`);
    await page.getByTestId("reveal-explanation-btn").click();
    const explanation = page.getByTestId("concept-explanation");
    await expect(explanation.locator(".katex-html .mop", { hasText: op }).first()).toBeVisible();
    if (id === "boost-dist-005") {
      await expect(explanation.locator(".katex-html", { hasText: "∞" }).first()).toBeVisible();
    }
  });
}

// 회귀: Var·MSE 같은 여러 글자 이름도 맨 글자로 쓰면 V·a·r 이탤릭 곱이 된다.
// 연산자는 \operatorname{} (mop 안의 mathrm), 이름은 \mathrm{} 로 한 덩어리로 그려지는지 본다.
for (const [id, cls, name] of [
  ["boost-dl-008", "mop", "Var"],
  ["boost-stat-006", "mop", "Cov"],
  ["boost-ml-013", "mop", "Lift"], // boost-ml-028(sigmoid)은 2026-12-14 숨김(P0 잔존). 숨김을 풀면 되돌린다
  ["boost-dist-001", "mop", "Bern"],
  ["boost-ml-001", "mord", "MSE"],
  ["boost-stat-009", "mord", "SST"],
] as const) {
  test(`해설 수식의 ${name} 는 한 덩어리 이름으로 렌더링된다 (${id})`, async ({ page }) => {
    await page.goto(`/questions/${id}`);
    await page.getByTestId("reveal-explanation-btn").click();
    const explanation = page.getByTestId("concept-explanation");
    await expect(explanation.locator(`.katex-html .${cls} > .mathrm`, { hasText: new RegExp(`^${name}$`) }).first()).toBeVisible();
  });
}

// 회귀: 원문 수식 오류 수정. 분산 자리에 표준편차(√)를 쓰지 않고, 집합 중괄호(\\{ → 줄바꿈)가 사라지지 않는다.
test("가중치 초기화의 분산은 1/n_in 이다 (boost-dl-008)", async ({ page }) => {
  await page.goto("/questions/boost-dl-008");
  await page.getByTestId("reveal-explanation-btn").click();
  const tex = page.getByTestId("concept-explanation").locator(".katex-mathml annotation");
  await expect(tex.filter({ hasText: String.raw`\operatorname{Var}(W) = \frac{1}{n_{\text{in}}}` })).toHaveCount(1);
  await expect(tex.filter({ hasText: /Var\(W\) = \\sqrt/ })).toHaveCount(0);
});

test("연관규칙 예시의 거래 집합은 중괄호로 그려진다 (boost-ml-013)", async ({ page }) => {
  await page.goto("/questions/boost-ml-013");
  await page.getByTestId("reveal-explanation-btn").click();
  const explanation = page.getByTestId("concept-explanation");
  await expect(explanation.locator(".katex-html", { hasText: "{no.2,no.3,no.4}" }).first()).toBeVisible();
  await expect(explanation.locator(".katex-html .newline")).toHaveCount(0);
});

// 회귀(2026-12-10 E2E 점검): 직무 대시보드의 "퀴즈 카드 풀기"가 다른 트랙(정보처리기사·금융) 카드까지 930장을 보였다.
test("직무 대시보드의 퀴즈 카드 풀기는 그 직무 카드만 보인다 (mle)", async ({ page }) => {
  await page.goto("/roles/mle");
  await page.getByRole("link", { name: "퀴즈 카드 풀기" }).click();
  await expect(page).toHaveURL(/role=mle/);
  await expect(page.getByTestId("card-list-role")).toHaveValue("mle");
  const rows = page.locator("main li");
  await expect(rows.first()).toBeVisible();
  await expect(page.locator("main li a[href^='/questions/eip-']")).toHaveCount(0);
  await expect(page.locator("main li a[href^='/questions/cim-'], main li a[href^='/questions/cca-']")).toHaveCount(0);
});

// 서술형 자가 채점: rubric 은 카드 응답에 없고 제출 뒤에만 보인다. 표시하지 않은 항목은 0점(점수를 지어내지 않는다).
test("퀴즈 카드: 제출 뒤 루브릭으로 자가 채점하고 GRADER 규칙대로 합산한다 (io-mlsd-q01)", async ({ page }) => {
  await page.goto("/questions/io-mlsd-q01");
  await expect(page.getByTestId("rubric-self-grade")).toHaveCount(0);
  await expect(page.locator("main")).not.toContainText("요구사항을 확인하지 않고 모델 아키텍처부터");
  await page.locator("#main-open-answer").fill("요구사항부터 확인한다");
  await page.getByTestId("submit-main-answer-btn").click();
  const result = page.getByTestId("rubric-self-grade-result");
  await expect(result).toContainText("0 / 10점");
  await expect(result).toContainText("미달");
  for (const id of ["c1", "c2", "c3", "c4"]) await page.getByTestId(`rubric-criterion-${id}`).check();
  // 필수 개념을 하나도 표시하지 않았으므로 10점이어도 최대 부분 점수
  await expect(result).toContainText("10 / 10점");
  await expect(result).toContainText("부분");
  for (const i of [0, 1, 2, 3]) await page.getByTestId(`rubric-musthave-${i}`).check();
  await expect(result).toContainText("통과");
  await page.getByTestId("rubric-deduction-0").check();
  await expect(result).toContainText("8 / 10점");
});
