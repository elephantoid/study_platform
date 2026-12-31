import { test } from "node:test";
import assert from "node:assert/strict";
import { CLEAR_STREAK, detailStats, dueAt, streak, weakQueue, wrongNote, type BankItem, type History } from "../../lib/eip/weak";

const DAY = 86_400_000;
const NOW = Date.parse("2027-02-01T00:00:00.000Z");
const at = (daysAgo: number) => new Date(NOW - daysAgo * DAY).toISOString();
const ok = (d: number) => ({ correct: true, at: at(d) });
const no = (d: number) => ({ correct: false, at: at(d) });

const BANK: BankItem[] = [
  { id: "a1", details: ["1.1.1"] },
  { id: "a2", details: ["1.1.1"] },
  { id: "b1", details: ["2.4.4"] },
  { id: "b2", details: ["2.4.4"] },
  { id: "c1", details: ["3.1.3"] },
  { id: "c2", details: ["3.1.3"] },
  { id: "n1", details: [] },
];

test("연속 정답 수와 다음 출제 시각: 오답이면 바로, 정답 1·2·3회면 1·3·7일 뒤", () => {
  assert.equal(streak(undefined), null);
  assert.equal(streak([ok(5), no(4), ok(3), ok(2)]), 2);
  assert.equal(streak([ok(2), no(1)]), 0);
  assert.equal(dueAt([no(1)]), NOW - DAY);
  assert.equal(dueAt([no(9), ok(8)]), NOW - 8 * DAY + 1 * DAY);
  assert.equal(dueAt([no(9), ok(8), ok(5)]), NOW - 5 * DAY + 3 * DAY);
  assert.equal(dueAt([ok(9), ok(8), ok(7)]), NOW - 7 * DAY + 7 * DAY);
  // 순서가 섞여 저장돼도 시각순으로 본다
  assert.equal(streak([ok(1), no(3)]), 1);
});

test("오답노트: 틀린 뒤 CLEAR_STREAK 번 연속 맞히면 빠진다, 최근 오답 순", () => {
  const h: History = {
    a1: [no(5)],
    a2: [no(10), ok(9)],
    b1: [no(4), ok(3), ok(2)],
    c1: [ok(1)],
    c2: [no(2), no(1)],
  };
  assert.equal(CLEAR_STREAK, 2);
  const w = wrongNote(h);
  assert.deepEqual(w.map((x) => x.id), ["c2", "a1", "a2"]);
  assert.deepEqual(w[0], { id: "c2", wrongCount: 2, lastWrongAt: at(1), streak: 0 });
});

test("세부항목 정답률: 문항마다 마지막 결과, 안 푼 세부항목은 평활값 0.5 로 약한 순 정렬", () => {
  const h: History = { a1: [ok(3)], a2: [no(3), ok(2)], b1: [ok(3), no(1)], b2: [no(2)] };
  const s = detailStats(BANK, h);
  const by = Object.fromEntries(s.map((x) => [x.detail, x]));
  assert.deepEqual([by["1.1.1"].correct, by["1.1.1"].answered, by["1.1.1"].rate], [2, 2, 1]);
  assert.deepEqual([by["2.4.4"].correct, by["2.4.4"].answered, by["2.4.4"].rate], [0, 2, 0]);
  assert.equal(by["3.1.3"].rate, null);
  assert.equal(by["3.1.3"].smoothed, 0.5);
  assert.deepEqual(s.map((x) => x.detail), ["2.4.4", "3.1.3", "1.1.1"]);
});

test("약점 우선 순서: 오답 → 복습 때 → 처음, 묶음 안에서는 약한 세부항목 먼저, 간격 안 문항은 빠진다", () => {
  const h: History = {
    a1: [ok(1)], // 정답 1회, 1일 간격 → 지금 복습 때
    a2: [ok(0.5)], // 아직 간격 안 → 제외
    b1: [no(1)], // 오답 (약한 세부항목)
    b2: [ok(3), no(0.1)], // 오답
    c1: [no(2)], // 오답 (안 푼 c2 때문에 3.1.3 평활 = (0+1)/(1+2))
  };
  const q = weakQueue(BANK, h, NOW, 50, 42);
  assert.deepEqual(q.map((x) => x.reason), ["wrong", "wrong", "wrong", "due", "new", "new"]);
  assert.deepEqual(new Set(q.slice(0, 2).map((x) => x.id)), new Set(["b1", "b2"])); // 2.4.4: 0/2 → 0.25
  assert.equal(q[2].id, "c1"); // 3.1.3: 0/1 → 0.333
  assert.equal(q[3].id, "a1");
  assert.ok(!q.some((x) => x.id === "a2"));
  assert.deepEqual(q.slice(4).map((x) => x.id), ["c2", "n1"]); // c2(0.333) 가 세부항목 없는 n1(0.5) 보다 먼저
});

test("같은 입력·seed 면 같은 순서이고 n 개로 자른다", () => {
  const q1 = weakQueue(BANK, {}, NOW, 3, 7);
  assert.deepEqual(q1, weakQueue(BANK, {}, NOW, 3, 7));
  assert.equal(q1.length, 3);
  assert.ok(q1.every((x) => x.reason === "new"));
  assert.deepEqual(weakQueue(BANK, {}, NOW, 0, 7), []);
});
