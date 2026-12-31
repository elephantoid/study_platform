import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { READINESS_RULE, readiness, type MockResult } from "../../lib/eip/readiness";
import { pickQuestions, scoreMock, type MockSubject } from "../../lib/eip/mock";
import type { ExamSpec } from "../../lib/content/types";

const mk = (day: number, average: number, scores: number[], status: MockResult["status"] = "pass"): MockResult => ({
  at: `2027-01-${String(day).padStart(2, "0")}T00:00:00.000Z`,
  seed: day,
  status,
  average,
  subjects: scores.map((score, i) => ({ id: `s${i + 1}`, name: `${i + 1}과목`, score })),
});

test("기준값: 최근 3회, 평균 70, 전 과목 50", () => {
  assert.deepEqual(READINESS_RULE, { window: 3, minAverage: 70, minSubject: 50 });
});

test("3회 연속 평균 70 이상·전 과목 50 이상이면 준비 완료", () => {
  const r = readiness([mk(1, 72, [70, 70, 75, 73]), mk(2, 70, [50, 80, 75, 75]), mk(3, 85, [90, 80, 85, 85])]);
  assert.equal(r.ready, true);
  assert.deepEqual(r.meets, [true, true, true]);
});

test("2회뿐이면 준비 중", () => {
  const r = readiness([mk(1, 80, [80, 80, 80, 80]), mk(2, 80, [80, 80, 80, 80])]);
  assert.equal(r.ready, false);
  assert.match(r.reason, /1회 더/);
});

test("한 회차라도 과목 50 미만이면 미달 (평균이 높아도)", () => {
  const r = readiness([mk(1, 80, [80, 80, 80, 80]), mk(2, 75, [45, 85, 85, 85]), mk(3, 80, [80, 80, 80, 80])]);
  assert.equal(r.ready, false);
  assert.deepEqual(r.meets, [true, false, true]);
});

test("3회 평균의 평균이 아니라 회차마다 본다: 69.9 한 번이면 미달", () => {
  const r = readiness([mk(1, 95, [95, 95, 95, 95]), mk(2, 69.9, [70, 70, 70, 69.6]), mk(3, 95, [95, 95, 95, 95])]);
  assert.equal(r.ready, false);
});

test("최근 3회만 본다: 오래된 미달은 영향 없고, 미완료 회차는 세지 않는다", () => {
  const old = mk(1, 40, [30, 40, 50, 40], "fail");
  const good = [mk(2, 75, [60, 80, 80, 80]), mk(4, 75, [60, 80, 80, 80]), mk(5, 75, [60, 80, 80, 80])];
  const incomplete = mk(3, 10, [10, 10, 10, 10], "incomplete");
  const r = readiness([good[2], old, incomplete, good[0], good[1]]); // 순서가 섞여도 시각순
  assert.equal(r.ready, true);
  assert.deepEqual(r.recent.map((x) => x.seed), [2, 4, 5]);
});

/** 실제 manifest examSpec 으로 모의고사 채점과 과락 판정 경계를 확인한다(숫자를 테스트에 하드코딩하지 않는다). */
const manifest = JSON.parse(fs.readFileSync(path.join(process.cwd(), "pipeline", "manifests", "exams", "eip-w-2027.json"), "utf8")) as { examSpec: ExamSpec };
const SPEC = manifest.examSpec;

test("manifest 시험 구조: 4과목 × 20문항, 120분, 과락 40%, 평균 60%", () => {
  assert.deepEqual(
    [SPEC.subjects, SPEC.questionsPerSubject, SPEC.minutes, SPEC.subjectPassRatio, SPEC.averagePassRatio],
    [4, 20, 120, 0.4, 0.6]
  );
});

const pool: MockSubject[] = Array.from({ length: SPEC.subjects }, (_, i) => ({
  id: `s${i}`,
  name: `${i + 1}과목`,
  questionIds: Array.from({ length: 30 }, (_, j) => `q${i}-${j}`),
}));
const paper = pickQuestions(pool, 2027, SPEC.questionsPerSubject);
const all = new Set(paper.flatMap((s) => s.questionIds));
const take = (counts: number[]) => new Set(paper.flatMap((s, i) => s.questionIds.slice(0, counts[i])));

test("과락 경계: 한 과목 8/20(40점)은 통과, 7/20(35점)은 평균이 높아도 불합격", () => {
  const pass = scoreMock(SPEC, paper, take([8, 16, 16, 20]), all); // 평균 (40+80+80+100)/4 = 75
  assert.equal(pass.status, "pass");
  const fail = scoreMock(SPEC, paper, take([7, 20, 20, 20]), all); // 평균 83.75 이지만 과락
  assert.equal(fail.status, "fail");
  assert.deepEqual(fail.subjects.map((s) => s.failed), [true, false, false, false]);
});

test("평균 경계: 48/80(평균 60)은 합격, 47/80 은 불합격", () => {
  assert.equal(scoreMock(SPEC, paper, take([12, 12, 12, 12]), all).status, "pass");
  assert.equal(scoreMock(SPEC, paper, take([11, 12, 12, 12]), all).status, "fail");
});

test("모의고사 결과를 준비도로: 채점 결과 3회가 기준을 넘으면 준비 완료", () => {
  const results = [take([15, 15, 14, 14]), take([16, 15, 14, 12]), take([18, 17, 16, 13])].map((c, i) => {
    const v = scoreMock(SPEC, paper, c, all);
    return { at: `2027-01-0${i + 1}T00:00:00Z`, seed: i, status: v.status, average: v.average, subjects: v.subjects.map((s) => ({ id: s.id, name: s.name, score: s.score })) };
  });
  assert.deepEqual(results.map((r) => r.average), [72.5, 71.3, 80]);
  assert.equal(readiness(results).ready, true);
});
