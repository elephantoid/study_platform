import { test, expect } from "./fixtures";
import type { Page } from "@playwright/test";

/**
 * 발표 연습 /interview/present (docs/AI_INTERVIEWER.md §5.5·§7, docs/API.md §8.4).
 * - 파일 모드(CI `ui`): 저장소가 없다는 안내. 채점 기준 없는 카드는 막는다.
 * - API 모드, AI 꺼짐(CI `parity` 본 실행): "로컬 모델을 쓸 수 없음".
 * - AI 모드(STUDY_AI_E2E=1): Rust 서버 + 가짜 Ollama. 글 발표(카드·자유 주제).
 * - 녹음(STUDY_STT_E2E=1): 같은 가짜가 whisper-server 도 흉내 낸다 (tests/e2e/ollama-mock.ts TALK_TRANSCRIPT).
 *   마이크만 바꾼다: getUserMedia 가 WebAudio 발진기 스트림을 준다. MediaRecorder·Blob·Server Action 업로드·서버의
 *   머리 바이트 검사는 실제 코드다. (`--use-fake-device-for-media-stream` 은 macOS 헤드리스에서 OS 마이크 권한을
 *   기다리며 멈춰 로컬에서 재현되지 않는다.)
 */
const API_MODE = Boolean(process.env.STUDY_API_URL?.trim());
const AI_MODE = API_MODE && process.env.STUDY_AI_E2E === "1";
const STT_MODE = AI_MODE && process.env.STUDY_STT_E2E === "1";
const CARD = "cme295-2025au-l01-q01";
/** 가짜 Ollama·whisper (tests/e2e/ollama-mock.ts). */
const MOCK = `http://127.0.0.1:${process.env.OLLAMA_MOCK_PORT ?? 11555}`;

test.describe.configure({ mode: "serial" });

/** 문서 폭뿐 아니라 발표 화면 요소의 경계도 잰다 (바깥 레이아웃이 overflow-x: clip). */
async function expectNoOverflow(page: Page) {
  const o = await page.evaluate(() => {
    const widest = [...document.querySelectorAll<HTMLElement>("[data-testid^=present-] *, [data-testid^=present-]")]
      .filter((el) => el.getBoundingClientRect().right > window.innerWidth + 1)
      .slice(0, 3)
      .map((el) => `${el.tagName}.${el.className}`.slice(0, 120));
    return { sw: document.documentElement.scrollWidth, vw: window.innerWidth, widest };
  });
  expect(o.widest, JSON.stringify(o)).toEqual([]);
  expect(o.sw).toBeLessThanOrEqual(o.vw);
}

test("채점 기준이 없는 카드는 발표 주제로 쓰지 않는다", async ({ page }) => {
  await page.goto("/interview/present?cardId=eip-sw-q014");
  await expect(page.getByTestId("present-not-gradable")).toBeVisible();
});

test.describe("파일 모드", () => {
  test.skip(API_MODE, "STUDY_API_URL 이 있으면 다른 테스트가 대신한다");
  test("API 서버가 필요하다는 안내", async ({ page }) => {
    await page.goto("/interview/present");
    await expect(page.getByTestId("present-file-mode-notice")).toBeVisible();
    await expect(page.getByTestId("present-setup")).toHaveCount(0);
  });
});

test.describe("API 모드, AI 꺼짐", () => {
  test.skip(!API_MODE || AI_MODE, "토큰 없는 API 모드에서만");
  test("로컬 모델을 쓸 수 없다는 안내", async ({ page }) => {
    await page.goto("/interview/present");
    await expect(page.getByTestId("present-unavailable")).toBeVisible();
  });
});

test.describe("AI 모드: 글 발표", () => {
  test.skip(!AI_MODE, "STUDY_AI_E2E=1 + 토큰 + 가짜 Ollama");

  test("카드 주제: 시간은 코드가, 점수는 발표 인용과 함께, 청중 질문은 서버가 고른다", async ({ page }) => {
    await page.goto(`/interview/ai/${CARD}`);
    await page.getByTestId("ai-present-link").click();
    await expect(page).toHaveURL(new RegExp(`/interview/present\\?cardId=${CARD}$`));
    await expect(page.getByTestId("present-card")).toContainText("accuracy");
    await page.getByTestId("present-minutes-3").click();
    await page.getByTestId("present-mode-text").click();
    const first = "결론부터 말하면 불균형 데이터에서는 accuracy 만 보면 안 됩니다.";
    const second = "precision 과 recall 을 함께 보고 F1 으로 요약합니다.";
    await page.getByTestId("present-text").fill(`${first}\n${second}`);
    await expect(page.getByTestId("present-text-estimate")).toContainText("목표 3분");
    await page.getByTestId("present-submit-text").click();

    const result = page.getByTestId("present-result");
    await expect(result.getByTestId("present-timing")).toContainText("예상");
    await expect(result.getByTestId("present-pace")).toHaveText("짧음");
    await expect(result.getByTestId("present-axes")).toBeVisible();
    const structure = result.getByTestId("present-axis-structure");
    await expect(structure).toContainText("3 / 4");
    // 인용은 발표 원문 구간이다 (서버 talk_span: 끝의 마침표처럼 정규화에서 빠지는 문자는 경계 밖).
    await expect(structure.getByTestId("present-quote")).toHaveText(`“${first.replace(/\.$/, "")}”`);
    // 가짜 모델이 발표에 없는 말을 인용했다: 서버가 점수를 버린다.
    await expect(result.getByTestId("present-axis-clarity")).toContainText("근거 인용 없음");
    await expect(result.getByTestId("present-axis-preparedness")).toContainText("2 / 4");
    // 지어낸 약점 질문은 버리고, 발표를 인용한 것만 남는다.
    const questions = result.getByTestId("present-question");
    await expect(questions).toHaveCount(1);
    await expect(questions.first()).toHaveAttribute("data-kind", "weakSpot");
    await expect(questions.first()).toContainText("숫자로 설명");
    await expect(questions.first().getByTestId("present-quote")).toHaveText(`“${second.replace(/\.$/, "")}”`);
    await expect(result).not.toContainText("지어낸 약점 질문");
    await expectNoOverflow(page);

    await page.getByTestId("present-again").click();
    await expect(page.getByTestId("present-text")).toHaveValue("");
  });

  test("자유 주제: 주제를 적어야 내고, 준비도는 평가하지 않는다", async ({ page }) => {
    await page.goto("/interview");
    await page.getByTestId("present-link").click();
    await expect(page).toHaveURL(/\/interview\/present$/);
    await page.getByTestId("present-mode-text").click();
    await page.getByTestId("present-text").fill("결론부터 말하면 쓰기 시 무효화가 가장 단순합니다.\nTTL 만 쓰면 오래된 값이 보일 수 있습니다.");
    await expect(page.getByTestId("present-submit-text")).toBeDisabled();
    await page.getByTestId("present-topic").fill("캐시 무효화 전략");
    await page.getByTestId("present-submit-text").click();
    const result = page.getByTestId("present-result");
    await expect(result.getByTestId("present-axis-structure")).toContainText("3 / 4");
    await expect(result.getByTestId("present-axis-preparedness")).toHaveCount(0);
    await expectNoOverflow(page);
  });

  test("보안 컨텍스트가 아니면 녹음 대신 글 발표를 권한다", async ({ page }) => {
    // 폰에서 http://192.168.x.x 로 들어온 경우: getUserMedia 가 없다 (§5.5 모바일 제약 1).
    await page.addInitScript(() => Object.defineProperty(window, "isSecureContext", { get: () => false }));
    await page.goto("/interview/present");
    await expect(page.getByTestId("present-mode-record")).toBeDisabled();
    await expect(page.getByTestId("present-text")).toBeVisible();
    if (STT_MODE) await expect(page.getByTestId("present-no-record")).toContainText("HTTPS");
  });
});

test.describe("AI 모드: 녹음 발표", () => {
  test.skip(!STT_MODE, "STUDY_STT_E2E=1 + 가짜 whisper (ollama-mock 의 /<비밀>/inference)");

  test("녹음 → 일시정지(화면 가림) → 이어서 → 제출: 전사·시간·침묵을 보여 준다", async ({ page }) => {
    await page.addInitScript(() => {
      navigator.mediaDevices.getUserMedia = async () => {
        const ctx = new AudioContext();
        const osc = ctx.createOscillator();
        const dst = ctx.createMediaStreamDestination();
        osc.connect(dst);
        osc.start();
        void ctx.resume();
        return dst.stream;
      };
    });
    await page.goto("/interview/present");
    await page.getByTestId("present-topic").fill("캐시 무효화 전략");
    await page.getByTestId("present-minutes-5").click();
    await page.getByTestId("present-record-start").click();
    await expect(page.getByTestId("present-record-state")).toContainText("녹음 중");
    await expect(page.getByTestId("present-elapsed")).toHaveText("0:03", { timeout: 8_000 });

    // 다른 앱으로 간 것처럼: 녹음기를 멈추지 않고 일시정지해 그때까지를 보존한다.
    await page.evaluate(() => {
      Object.defineProperty(document, "hidden", { configurable: true, get: () => true });
      document.dispatchEvent(new Event("visibilitychange"));
    });
    await expect(page.getByTestId("present-record-state")).toContainText("일시정지");
    await expect(page.getByTestId("present-record-notice")).toContainText("일시정지");
    await page.evaluate(() => {
      Object.defineProperty(document, "hidden", { configurable: true, get: () => false });
      document.dispatchEvent(new Event("visibilitychange"));
    });
    await page.getByTestId("present-record-resume").click();
    await expect(page.getByTestId("present-record-state")).toContainText("녹음 중");
    await page.waitForTimeout(1200);
    await page.getByTestId("present-record-stop").click();
    await expect(page.getByTestId("present-preview")).toBeVisible();
    await page.getByTestId("present-submit-audio").click();

    const result = page.getByTestId("present-result");
    // 길이·침묵은 가짜 whisper 의 세그먼트 시각에서 서버 코드가 잰 값이다 (duration 12 s, 3.5 → 8.0 s 침묵).
    await expect(result.getByTestId("present-timing")).toContainText("녹음 0:12 / 목표 5분");
    await expect(result.getByTestId("present-pace")).toHaveText("짧음");
    await expect(result.getByTestId("present-rate")).toContainText("분당");
    await expect(result.getByTestId("present-pauses")).toContainText("1번");
    await expect(result.getByTestId("present-axis-structure").getByTestId("present-quote")).toContainText("결론부터 말하면");
    await result.getByTestId("present-transcript").locator("summary").click();
    await expect(result.getByTestId("present-transcript")).toContainText("TTL 만 쓰면");
    await expectNoOverflow(page);

    // 가짜 전사는 녹음 내용과 상관없다: 일시정지 앞뒤가 한 파일에 들어갔는지는 올라간 바이트로 본다.
    // 녹음기 하나 → EBML 머리 1개. 약 4초(32 kbps, 실측 1초 ≈ 4 KB) → 뒤 1초만 올라갔다면 10 KB 에 못 미친다.
    const stt = (await (await page.request.get(`${MOCK}/__e2e/last-stt`)).json()) as { bytes: number; ebmlHeaders: number };
    expect(stt.ebmlHeaders).toBe(1);
    expect(stt.bytes).toBeGreaterThan(10_000);
  });

  test("11 MB 녹음도 잘리지 않고 올라간다 (proxy 본문 복제 상한 10 MB 를 넘는 크기)", async ({ page }) => {
    // 녹음기만 바꾼다: 머리가 webm(EBML)인 11 MB Blob 을 내는 MediaRecorder.
    await page.addInitScript(() => {
      navigator.mediaDevices.getUserMedia = async () => new MediaStream();
      class BigRecorder extends EventTarget {
        state: RecordingState = "inactive";
        mimeType = "audio/webm;codecs=opus";
        ondataavailable: ((e: BlobEvent) => void) | null = null;
        onstop: (() => void) | null = null;
        onerror: (() => void) | null = null;
        static isTypeSupported(t: string) {
          return t.startsWith("audio/webm");
        }
        start() {
          this.state = "recording";
        }
        pause() {
          this.state = "paused";
        }
        resume() {
          this.state = "recording";
        }
        requestData() {}
        stop() {
          this.state = "inactive";
          const bytes = new Uint8Array(11 * 1024 * 1024);
          bytes.set([0x1a, 0x45, 0xdf, 0xa3]);
          this.ondataavailable?.({ data: new Blob([bytes], { type: this.mimeType }) } as BlobEvent);
          setTimeout(() => this.onstop?.(), 0);
        }
      }
      (window as unknown as { MediaRecorder: unknown }).MediaRecorder = BigRecorder;
    });
    await page.goto("/interview/present");
    await page.getByTestId("present-topic").fill("큰 녹음");
    await page.getByTestId("present-record-start").click();
    await page.getByTestId("present-record-stop").click();
    await page.getByTestId("present-submit-audio").click();
    await expect(page.getByTestId("present-result").getByTestId("present-timing")).toContainText("녹음 0:12");
    const stt = (await (await page.request.get(`${MOCK}/__e2e/last-stt`)).json()) as { bytes: number };
    expect(stt.bytes).toBe(11 * 1024 * 1024);
  });
});
