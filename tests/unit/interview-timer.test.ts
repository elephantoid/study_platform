import assert from "node:assert/strict";
import { test } from "node:test";
import { MAX_ELAPSED_SEC, elapsedSec, formatClock, remainingMs } from "../../lib/interview/timer";

test("남은 시간은 0 아래로 내려가지 않고, 끝나는 순간 정확히 0 이다", () => {
  const t0 = 1_000_000;
  assert.equal(remainingMs(t0, 180, t0), 180_000);
  assert.equal(remainingMs(t0, 180, t0 + 179_999), 1);
  assert.equal(remainingMs(t0, 180, t0 + 180_000), 0);
  assert.equal(remainingMs(t0, 180, t0 + 999_999), 0);
});

test("경과 초는 내림이고, 시계가 뒤로 가도 음수가 아니며, 서버 상한(86400)에서 자른다", () => {
  const t0 = 5_000;
  assert.equal(elapsedSec(t0, t0 + 1_999), 1);
  assert.equal(elapsedSec(t0, t0 - 10_000), 0);
  assert.equal(elapsedSec(t0, t0 + 10 * 86_400_000), MAX_ELAPSED_SEC);
});

test("시계 표기: mm:ss, 1시간 이상은 h:mm:ss, 남은 1초 미만은 올린다", () => {
  assert.equal(formatClock(480_000), "08:00");
  assert.equal(formatClock(2_100_000), "35:00");
  assert.equal(formatClock(1), "00:01");
  assert.equal(formatClock(0), "00:00");
  assert.equal(formatClock(3_600_000), "1:00:00");
  assert.equal(formatClock(-5), "00:00");
});
