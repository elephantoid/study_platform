import { test } from "node:test";
import assert from "node:assert/strict";
import { formatRemaining, pickQuestions, scoreMock as score, type MockSubject } from "../../lib/eip/mock";
import type { ExamSpec } from "../../lib/content/types";

const SPEC: ExamSpec = {
  track: "eip", rootTopic: "eip-written", name: "정보처리기사 필기", subjects: 4, questionsPerSubject: 20,
  minutes: 120, subjectPassRatio: 0.4, averagePassRatio: 0.6, choiceCount: 4,
};
const allIds = (subjects: MockSubject[]) => new Set(subjects.flatMap((s) => s.questionIds));
/** 기본은 모든 문항에 답한 시험지 */
const scoreMock = (subjects: MockSubject[], correct: Set<string>, answered = allIds(subjects)) => score(SPEC, subjects, correct, answered);

const ids = (p: string, n: number) => Array.from({ length: n }, (_, i) => `${p}-${String(i).padStart(3, "0")}`);
const POOL: MockSubject[] = [
  { id: "s1", name: "1과목", questionIds: ids("a", 40) },
  { id: "s2", name: "2과목", questionIds: ids("b", 25) },
  { id: "s3", name: "3과목", questionIds: ids("c", 20) },
  { id: "s4", name: "4과목", questionIds: ids("d", 30) },
];

test("과목마다 20문항을 겹치지 않게 뽑고 같은 seed 면 같은 시험지", () => {
  const a = pickQuestions(POOL, 7, 20);
  assert.deepEqual(a, pickQuestions(POOL, 7, 20));
  assert.notDeepEqual(a.map((s) => s.questionIds), pickQuestions(POOL, 8, 20).map((s) => s.questionIds));
  for (const [i, s] of a.entries()) {
    assert.equal(s.questionIds.length, 20);
    assert.equal(new Set(s.questionIds).size, 20);
    assert.ok(s.questionIds.every((q) => POOL[i].questionIds.includes(q)));
  }
});

test("문항이 모자란 과목은 있는 만큼만 낸다", () => {
  const p = pickQuestions([{ id: "x", name: "x", questionIds: ids("x", 5) }], 1, 20);
  assert.equal(p[0].questionIds.length, 5);
});

const paper = pickQuestions(POOL, 3, 20);
const correctFirst = (counts: number[]) => new Set(paper.flatMap((s, i) => s.questionIds.slice(0, counts[i])));

test("합격: 모든 과목 8문항(40점) 이상, 평균 60점 이상", () => {
  const v = scoreMock(paper, correctFirst([12, 12, 12, 12]));
  assert.equal(v.official, true);
  assert.equal(v.average, 60);
  assert.equal(v.status, "pass");
  assert.equal(v.passed, true);
});

test("과락: 평균이 높아도 한 과목이 7문항(35점)이면 불합격", () => {
  const v = scoreMock(paper, correctFirst([20, 20, 20, 7]));
  assert.equal(v.subjects[3].score, 35);
  assert.equal(v.subjects[3].failed, true);
  assert.ok(v.average >= 60);
  assert.equal(v.passed, false);
  assert.match(v.reason, /과락: 4과목/);
});

test("경계: 정확히 8문항(40점)은 과락이 아니다", () => {
  const v = scoreMock(paper, correctFirst([8, 20, 20, 20]));
  assert.equal(v.subjects[0].failed, false);
  assert.equal(v.passed, true);
});

test("평균 미달: 과락이 없어도 평균 60점 미만이면 불합격", () => {
  const v = scoreMock(paper, correctFirst([11, 11, 11, 11])); // 55점
  assert.equal(v.passed, false);
  assert.match(v.reason, /평균 55점/);
});

test("일부 과목만 출제되면 점수가 높아도 합격이라 하지 않는다(미완료)", () => {
  const v = scoreMock([{ id: "s2", name: "2과목", questionIds: ids("b", 20) }], new Set(ids("b", 15)));
  assert.equal(v.official, false);
  assert.equal(v.subjects[0].score, 75);
  assert.equal(v.status, "incomplete");
  assert.equal(v.passed, false);
  assert.match(v.reason, /판정하지 않습니다: 출제 문항이 실제 시험\(4과목 × 20문항\)보다 적습니다/);
});

test("공식 시험지라도 미응답이 있으면 합격/불합격을 내지 않는다", () => {
  const answered = allIds(paper);
  answered.delete(paper[3].questionIds[19]); // 맞힌 것과 무관한 1문항을 비운다
  const pass = scoreMock(paper, correctFirst([20, 20, 20, 19]), answered);
  assert.equal(pass.official, true);
  assert.equal(pass.unanswered, 1);
  assert.equal(pass.status, "incomplete");
  assert.equal(pass.passed, false);
  assert.match(pass.reason, /답하지 않은 문항이 1개입니다/);
  // 과락 점수여도 마찬가지: 판정 대신 참고 점수만 준다
  const low = scoreMock(paper, correctFirst([0, 0, 0, 0]), answered);
  assert.equal(low.status, "incomplete");
  assert.match(low.reason, /참고로 지금 점수는 과락/);
});

test("모두 답하고 기준 미달이면 불합격", () => {
  assert.equal(scoreMock(paper, correctFirst([20, 20, 20, 7])).status, "fail");
});

test("남은 시간 표시", () => {
  assert.equal(formatRemaining(120 * 60 * 1000), "2:00:00");
  assert.equal(formatRemaining(59 * 1000 + 1), "01:00");
  assert.equal(formatRemaining(-5), "00:00");
});
